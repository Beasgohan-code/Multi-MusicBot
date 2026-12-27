//! Fiona-style periodic liveness probe integrated into the Rust runtime.
//! Best effort only: never overrides hosting policy or restarts the dispatcher.
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

fn target(explicit: Option<&str>, render: Option<&str>, enabled: Option<&str>) -> Result<Option<reqwest::Url>, ()> {
    let base = explicit.filter(|s| !s.trim().is_empty())
        .or_else(|| render.filter(|s| !s.trim().is_empty()));
    if let Some(flag) = enabled {
        if !matches!(flag.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on") {
            return Ok(None);
        }
    }
    let Some(base) = base else { return Ok(None); };
    let mut url = reqwest::Url::parse(base.trim()).map_err(|_| ())?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none()
        || !url.username().is_empty() || url.password().is_some()
        || url.query().is_some() || url.fragment().is_some() {
        return Err(());
    }
    let path = url.path().trim_end_matches('/');
    let path = if path.ends_with("/live") || path.ends_with("/ping") {
        path.to_string()
    } else { format!("{path}/live") };
    url.set_path(&path);
    Ok(Some(url))
}

/// Invalid, negative or overflowing values use defaults; valid numbers clamp.
fn bounded_seconds(value: Option<&str>, default: u64, min: u64, max: u64) -> Duration {
    let seconds = value.and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(default);
    Duration::from_secs(seconds.clamp(min, max))
}

fn timing(name: &str, default: u64, min: u64, max: u64) -> Duration {
    bounded_seconds(std::env::var(name).ok().as_deref(), default, min, max)
}

async fn ping(client: &reqwest::Client, url: &reqwest::Url) -> bool {
    // Only headers/status are required; never accumulate the response body.
    client.get(url.clone()).send().await.map(|r| r.status().is_success()).unwrap_or(false)
}

async fn loop_with_timing(client: reqwest::Client, url: reqwest::Url,
    shutdown: CancellationToken, delay: Duration, interval: Duration) {
    tokio::select! { biased;
        _ = shutdown.cancelled() => return,
        _ = tokio::time::sleep(delay) => {}
    }
    let mut failing = false;
    loop {
        let ok = tokio::select! { biased;
            _ = shutdown.cancelled() => return,
            ok = ping(&client, &url) => ok,
        };
        if !ok && !failing { warn!("Keep-alive liveness request failed; no restart attempted"); }
        if ok && failing { info!("Keep-alive liveness request recovered"); }
        failing = !ok;
        tokio::select! { biased;
            _ = shutdown.cancelled() => return,
            _ = tokio::time::sleep(interval) => {}
        }
    }
}

pub async fn run(shutdown: CancellationToken) {
    let explicit = std::env::var("KEEP_ALIVE_PING_URL").ok();
    let render = std::env::var("RENDER_EXTERNAL_URL").ok();
    let enabled = std::env::var("KEEP_ALIVE_SELF_PING").ok();
    let url = match target(explicit.as_deref(), render.as_deref(), enabled.as_deref()) {
        Ok(Some(url)) => url,
        Ok(None) => { info!("Keep-alive self-ping disabled or no public URL configured"); return; }
        Err(()) => { warn!("Keep-alive configuration rejected: use HTTP(S) without credentials, query or fragment"); return; }
    };
    let interval = timing("KEEP_ALIVE_SELF_PING_INTERVAL", 300, 30, 3600);
    let timeout = timing("KEEP_ALIVE_PING_TIMEOUT", 10, 1, 30);
    let delay = timing("KEEP_ALIVE_SELF_PING_START_DELAY", 25, 0, 300);
    let client = match reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(timeout)
        .connect_timeout(timeout)
        .user_agent("MultiMusicBot-KeepAlive/1.0").build() {
        Ok(client) => client,
        Err(_) => { warn!("Keep-alive HTTP client unavailable"); return; }
    };
    info!(delay_secs = delay.as_secs(), interval_secs = interval.as_secs(),
        timeout_secs = timeout.as_secs(), "Keep-alive self-ping enabled; no anti-sleep guarantee");
    loop_with_timing(client, url, shutdown, delay, interval).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing_handles_invalid_extreme_and_normal_values() {
        for value in [None, Some("bad"), Some("-1"), Some("18446744073709551616")] {
            assert_eq!(bounded_seconds(value, 300, 30, 3600).as_secs(), 300);
        }
        assert_eq!(bounded_seconds(Some("0"), 300, 30, 3600).as_secs(), 30);
        assert_eq!(bounded_seconds(Some("99999"), 300, 30, 3600).as_secs(), 3600);
        assert_eq!(bounded_seconds(Some(" 60 "), 300, 30, 3600).as_secs(), 60);
        assert_eq!(bounded_seconds(Some("0"), 25, 0, 300).as_secs(), 0);
    }

    #[tokio::test]
    async fn cancellation_interrupts_hung_request() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = reqwest::Url::parse(&format!("http://{}/live", listener.local_addr().unwrap())).unwrap();
        let stop = CancellationToken::new();
        let client = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(30)).build().unwrap();
        let task = tokio::spawn(loop_with_timing(client, url, stop.clone(), Duration::ZERO, Duration::from_secs(300)));
        // Hold the connection open without any response. Cancellation must not
        // wait for the 30-second request timeout or 300-second interval.
        let (_socket, _) = tokio::time::timeout(Duration::from_secs(3), listener.accept()).await.unwrap().unwrap();
        stop.cancel();
        tokio::time::timeout(Duration::from_secs(2), task).await.unwrap().unwrap();
    }

    #[test]
    fn configuration_is_safe_and_fiona_style() {
        assert!(target(None, None, None).unwrap().is_none());
        assert!(target(None, Some("https://example.org"), Some("false")).unwrap().is_none());
        assert_eq!(target(None, Some("https://example.org/"), None).unwrap().unwrap().path(), "/live");
        assert_eq!(target(Some("https://example.org/ping"), None, None).unwrap().unwrap().path(), "/ping");
        for value in ["file:///tmp/a", "https://u:p@example.org", "https://example.org/?token=a", "https://example.org/#a", "broken"] {
            assert!(target(Some(value), None, None).is_err());
        }
    }

    #[tokio::test]
    async fn real_http_failure_recovery_and_cancellation() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            for code in [503, 200] {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut bytes = [0; 4096];
                let count = stream.read(&mut bytes).await.unwrap();
                assert!(String::from_utf8_lossy(&bytes[..count]).starts_with("GET /live "));
                stream.write_all(format!("HTTP/1.1 {code} Test\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await.unwrap();
            }
        });
        let client = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(2)).build().unwrap();
        let url = reqwest::Url::parse(&format!("http://{address}/live")).unwrap();
        assert!(!ping(&client, &url).await);
        assert!(ping(&client, &url).await);
        server.await.unwrap();
        let stop = CancellationToken::new();
        stop.cancel();
        tokio::time::timeout(Duration::from_secs(1), loop_with_timing(client, url, stop,
            Duration::from_secs(25), Duration::from_secs(300))).await.unwrap();
    }
}
