//! Bounded download buffers for UI images. This does not limit image decoder RAM.
use anyhow::{anyhow, Result};

pub async fn read_image_response(mut response: reqwest::Response, limit: usize) -> Result<Vec<u8>> {
    if !response.status().is_success() {
        return Err(anyhow!("image download returned non-success status"));
    }
    if response.content_length().is_some_and(|length| length > limit as u64) {
        return Err(anyhow!("image download exceeds size limit"));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await
        .map_err(|_| anyhow!("image download interrupted"))? {
        if bytes.len().saturating_add(chunk.len()) > limit {
            return Err(anyhow!("image download exceeds size limit"));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn local_response(reply: &'static [u8]) -> reqwest::Response {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 2048];
            let _ = socket.read(&mut request).await;
            let _ = socket.write_all(reply).await;
            let _ = socket.shutdown().await;
        });
        reqwest::Client::builder().no_proxy().timeout(std::time::Duration::from_secs(3))
            .build().unwrap().get(format!("http://{address}/art.png")).send().await.unwrap()
    }

    #[tokio::test]
    async fn exact_limit_and_empty_body_are_accepted() {
        let response = local_response(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nART!").await;
        assert_eq!(read_image_response(response, 4).await.unwrap(), b"ART!");
        let response = local_response(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").await;
        assert!(read_image_response(response, 4).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn declared_and_chunked_oversize_are_rejected() {
        let response = local_response(b"HTTP/1.1 200 OK\r\nContent-Length: 99999\r\n\r\n").await;
        assert!(read_image_response(response, 4).await.unwrap_err().to_string().contains("size limit"));
        let response = local_response(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nART!\r\n4\r\nMORE\r\n0\r\n\r\n").await;
        assert!(read_image_response(response, 7).await.unwrap_err().to_string().contains("size limit"));
    }

    #[tokio::test]
    async fn bad_status_and_interrupted_body_have_fixed_errors() {
        let response = local_response(b"HTTP/1.1 503 Unavailable\r\nContent-Length: 0\r\n\r\n").await;
        assert_eq!(read_image_response(response, 4).await.unwrap_err().to_string(), "image download returned non-success status");
        let response = local_response(b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\n\r\nART!").await;
        assert_eq!(read_image_response(response, 8).await.unwrap_err().to_string(), "image download interrupted");
    }
}
