//! Guarded quote backgrounds and bounded local WebM encodes; never shell or remote conversion.
use image::RgbaImage;
use std::{net::{IpAddr,Ipv4Addr,SocketAddr},time::Duration,process::Stdio,io::Cursor};
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Effect {Slide,Fade,Pop,Bounce}
const IMAGE_LIMIT:usize=2*1024*1024;
/// Narrow hosts only: no credentials, signed queries, redirects, arbitrary origins or ports.
pub fn image_url(value:&str)->Result<url::Url,&'static str> {
    if value.len()>512 {return Err("Image URL is too long");}
    let url=url::Url::parse(value).map_err(|_|"Invalid image URL")?;
    if url.scheme()!="https" || !url.username().is_empty() || url.password().is_some()
        || url.query().is_some() || url.fragment().is_some() || url.port_or_known_default()!=Some(443)
        || !matches!(url.host_str(),Some("iili.io"|"files.catbox.moe"|"raw.githubusercontent.com")) {
        return Err("Use a direct HTTPS image on iili.io, files.catbox.moe or raw.githubusercontent.com; no query, credentials or redirects");
    }
    Ok(url)
}
fn is_public_v4(ip:Ipv4Addr)->bool {
    let [a,b,c,_]=ip.octets();
    !(a==0 || a==10 || a==127 || a>=224 || (a==100&&(64..=127).contains(&b))
        || (a==169&&b==254) || (a==172&&(16..=31).contains(&b))
        || (a==192&&(b==168 || b==0 || (b==88&&c==99)))
        || (a==198&&(b==18 || b==19 || (b==51&&c==100))) || (a==203&&b==0&&c==113))
}
pub async fn background(value:&str)->Result<Vec<u8>,&'static str> {
    let url=image_url(value)?;let host=url.host_str().ok_or("Missing image host")?;
    let addresses=tokio::time::timeout(Duration::from_secs(2),tokio::net::lookup_host((host,443))).await
        .map_err(|_|"Image DNS timed out")?.map_err(|_|"Image DNS failed")?;
    let mut chosen=None;
    for address in addresses {
        match address.ip() {
            IpAddr::V4(ip) if is_public_v4(ip)=>{if chosen.is_none(){chosen=Some(ip);}},
            IpAddr::V4(_)=>return Err("Image host resolved to a non-public address"),
            IpAddr::V6(_)=>{}, // IPv6-only hosts are not supported by this narrow downloader.
        }
    }
    let ip=chosen.ok_or("No public IPv4 address for image host")?;
    let client=reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5)).resolve(host,SocketAddr::new(IpAddr::V4(ip),443)).build().map_err(|_|"Image client unavailable")?;
    let response=client.get(url.clone()).send().await.map_err(|_|"Image request failed")?;
    crate::utils::image_download::read_image_response(response,IMAGE_LIMIT).await.map_err(|_|"Image download failed or exceeded 2 MiB")
}
pub fn decode_background(bytes:Vec<u8>)->Result<RgbaImage,&'static str> {
    let mut reader=image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|_|"Invalid background image")?;
    let mut limits=image::Limits::default();limits.max_image_width=Some(2048);limits.max_image_height=Some(2048);limits.max_alloc=Some(16*1024*1024);
    reader.limits(limits);
    let decoded=reader.decode().map_err(|_|"Background image is invalid or exceeds decoding limits")?;
    Ok(decoded.resize_to_fill(512,512,image::imageops::FilterType::Triangle).to_rgba8())
}
fn filter(effect:Effect)->&'static str {
    match effect {
        Effect::Fade=>"fade=t=in:st=0:d=0.35,fade=t=out:st=1.65:d=0.35,format=yuv420p",
        Effect::Slide=>"pad=1024:512:512:0:color=black,crop=512:512:x='min(t*1280,512)':y=0,format=yuv420p",
        Effect::Pop=>"zoompan=z='if(lte(on,6),1.25-0.25*on/6,1)':x='iw/2-(iw/zoom/2)':y='ih/2-(ih/zoom/2)':d=1:s=512x512:fps=15,format=yuv420p",
        Effect::Bounce=>"scale=448:448,pad=512:560:32:56:color=black,crop=512:512:x=0:y='24+abs(sin(t*6.283))*24*max(0,1-t)',format=yuv420p",
    }
}
pub async fn animate(png:Vec<u8>,effect:Effect)->Result<Vec<u8>,&'static str> {
    if png.len()>512*1024 {return Err("Quote PNG exceeds encoding limit");}
    let dir=tempfile::tempdir().map_err(|_|"Could not create private quote workspace")?;
    let input=dir.path().join("input.png");let output=dir.path().join("quote.webm");
    tokio::fs::write(&input,png).await.map_err(|_|"Could not prepare quote image")?;
    let mut child=tokio::process::Command::new("ffmpeg")
        .kill_on_drop(true).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .args(["-nostdin","-hide_banner","-loglevel","error","-y","-threads","1","-filter_threads","1","-filter_complex_threads","1","-loop","1","-framerate","15","-i"])
        .arg(&input).args(["-t","2","-frames:v","30","-vf",filter(effect),"-an","-c:v","libvpx-vp9","-b:v","160k","-crf","40","-threads","1","-pix_fmt","yuv420p","-fs","250000"])
        .arg(&output).spawn().map_err(|_|"Animation requires ffmpeg with libvpx-vp9")?;
    let status=match tokio::time::timeout(Duration::from_secs(10),child.wait()).await {
        Ok(Ok(status))=>status,
        _=>{let _=child.kill().await;let _=child.wait().await;return Err("Quote animation failed or exceeded its time budget");}
    };
    if !status.success(){return Err("Quote animation encoder rejected this effect");}
    let size=tokio::fs::metadata(&output).await.map_err(|_|"Animation output missing")?.len();
    if size==0||size>256*1024 {return Err("Animation exceeds Telegram's 256 KiB video-sticker limit");}
    let bytes=tokio::fs::read(&output).await.map_err(|_|"Could not read quote animation")?;
    if !bytes.starts_with(&[0x1a,0x45,0xdf,0xa3]) {return Err("Encoder did not return WebM");}
    Ok(bytes)
}
#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;
    #[test]
    fn restrictive_urls_and_public_addresses() {
        assert!(image_url("https://iili.io/image.png").is_ok());
        for url in ["http://iili.io/a","https://iili.io.evil.invalid/a","https://user:pass@iili.io/a","https://iili.io/a?token=x","https://iili.io:8443/a","https://127.0.0.1/a","file:///etc/passwd"] {assert!(image_url(url).is_err(),"{url}");}
        for ip in [[127,0,0,1],[10,0,0,1],[169,254,169,254],[100,64,0,1],[192,168,0,1],[192,0,2,1],[198,51,100,1],[203,0,113,1],[224,0,0,1],[255,255,255,255]] {assert!(!is_public_v4(ip.into()));}
        assert!(is_public_v4([8,8,8,8].into()));
    }
    #[tokio::test]
    #[ignore = "requires ffmpeg/libvpx-vp9 and ffprobe; real encoder integration"]
    async fn all_effects_encode_valid_bounded_vp9_webm() {
        let mut png=Cursor::new(Vec::new());DynamicImage::new_rgba8(512,512).write_to(&mut png,image::ImageFormat::Png).unwrap();
        for effect in [Effect::Slide,Effect::Fade,Effect::Pop,Effect::Bounce] {
            let bytes=animate(png.get_ref().clone(),effect).await.unwrap();assert!(bytes.len()<=256*1024);
            let dir=tempfile::tempdir().unwrap();let file=dir.path().join("out.webm");tokio::fs::write(&file,bytes).await.unwrap();
            let output=tokio::process::Command::new("ffprobe").args(["-v","error","-select_streams","v:0","-show_entries","stream=codec_name,width,height:format=duration","-of","json"]).arg(file).output().await.unwrap();
            assert!(output.status.success());let info:serde_json::Value=serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(info["streams"][0]["codec_name"],"vp9");assert_eq!(info["streams"][0]["width"],512);assert_eq!(info["streams"][0]["height"],512);
            let duration=info["format"]["duration"].as_str().unwrap().parse::<f64>().unwrap();assert!(duration>0.0&&duration<=3.0);
        }
    }
}
