//! Reply-scoped sticker inspection and bounded extraction. No pack mutations.
use crate::core::AppState;
use crate::utils::premium_emoji::{escape_html,pe};
use crate::utils::rich_msg::{pbtn_url,BtnStyle};
use once_cell::sync::Lazy;
use std::{sync::Arc,pin::Pin,task::{Context,Poll},io::Cursor,time::Duration};
use teloxide::{prelude::*,net::Download,types::{InputFile,FileId}};
use tokio::io::AsyncWrite;
static SLOTS:Lazy<Arc<tokio::sync::Semaphore>>=Lazy::new(||Arc::new(tokio::sync::Semaphore::new(2)));
const LIMIT:usize=8*1024*1024;
pub const HELP:&str="<b>Stickers &amp; extraction</b>\n\nReply to a sticker:\n• <code>/stickerid</code> — copy its file ID\n• <code>/stickerinfo</code> or <code>/stinfo</code> — details and validated pack link\n• <code>/getsticker</code> — static sticker to PNG (512px maximum)\n\nReply to a Telegram MP4 animation:\n• <code>/getvideo</code> — extract its existing MP4 as video; no transcoding\n\nProtected content is refused. Maximum input: 8 MiB, two jobs at a time.\n\n<i>/kang, /unkang, /getvidsticker and /mmf are not yet available. Pack editing, GIF/WebM transcoding and meme rendering are not advertised as working.</i>";
struct BoundedBuffer {bytes:Vec<u8>}
impl AsyncWrite for BoundedBuffer {
    fn poll_write(mut self:Pin<&mut Self>,_:&mut Context<'_>,buf:&[u8])->Poll<std::io::Result<usize>> {
        if self.bytes.len().saturating_add(buf.len())>LIMIT {
            return Poll::Ready(Err(std::io::Error::new(std::io::ErrorKind::InvalidData,"media size limit")));
        }
        self.bytes.extend_from_slice(buf);Poll::Ready(Ok(buf.len()))
    }
    fn poll_flush(self:Pin<&mut Self>,_:&mut Context<'_>)->Poll<std::io::Result<()>> {Poll::Ready(Ok(()))}
    fn poll_shutdown(self:Pin<&mut Self>,_:&mut Context<'_>)->Poll<std::io::Result<()>> {Poll::Ready(Ok(()))}
}
fn pack_link(name:&str,custom_emoji:bool)->Option<String> {
    if !name.is_empty() && name.len()<=64 && name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_') {
        Some(format!("https://t.me/{}/{name}",if custom_emoji {"addemoji"}else{"addstickers"}))
    }else{None}
}
pub(crate) fn source_allowed(msg:&Message,reply:&Message)->bool {
    if reply.chat.id != msg.chat.id {return false;}
    let Ok(wire)=serde_json::to_value(reply) else {return false;};
    let Ok(chat)=serde_json::to_value(&msg.chat) else {return false;};
    ![wire.get("has_protected_content"),wire.get("chat").and_then(|v|v.get("has_protected_content")),chat.get("has_protected_content")]
        .iter().any(|value|value.and_then(|v|v.as_bool())==Some(true))
}
fn to_png(bytes:Vec<u8>)->Result<Vec<u8>,()> {
    let mut reader=image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|_|())?;
    let mut limits=image::Limits::default();limits.max_image_width=Some(512);limits.max_image_height=Some(512);limits.max_alloc=Some(16*1024*1024);
    reader.limits(limits);
    let image=reader.decode().map_err(|_|())?;
    let mut out=Cursor::new(Vec::new());image.write_to(&mut out,image::ImageFormat::Png).map_err(|_|())?;
    Ok(out.into_inner())
}
async fn notice(state:&Arc<AppState>,msg:&Message,text:&str) {
    let _=tokio::time::timeout(Duration::from_secs(3),state.tg_rich.send_message(msg.chat.id.0,text,None,Some(msg.id.0),true)).await;
}
async fn download(bot:&Bot,id:FileId)->Result<Vec<u8>,()> {
    let file=tokio::time::timeout(Duration::from_secs(5),async {bot.get_file(id).await}).await.map_err(|_|())?.map_err(|_|())?;
    if file.size as usize>LIMIT {return Err(());}
    let mut buffer=BoundedBuffer{bytes:Vec::new()};
    tokio::time::timeout(Duration::from_secs(10),bot.download_file(&file.path,&mut buffer)).await.map_err(|_|())?.map_err(|_|())?;
    if buffer.bytes.is_empty() {return Err(());}
    Ok(buffer.bytes)
}
pub async fn handle(bot:&Bot,msg:&Message,state:&Arc<AppState>,cmd:&str,args:&str)->ResponseResult<bool> {
    if !matches!(cmd,"stickers"|"stickerid"|"stickerinfo"|"stinfo"|"getsticker"|"getvideo") {return Ok(false);}
    if cmd=="stickers" {notice(state,msg,HELP).await;return Ok(true);}
    let Some(reply)=msg.reply_to_message() else {notice(state,msg,"Reply to a sticker (or MP4 animation for /getvideo). See /stickers.").await;return Ok(true);};
    if !source_allowed(msg,reply) {
        notice(state,msg,"Protected or cross-chat content cannot be extracted.").await;return Ok(true);
    }
    if !args.trim().is_empty() {notice(state,msg,"This command takes no arguments. Reply to the media; see /stickers.").await;return Ok(true);}
    let Some(permit)=Arc::clone(&SLOTS).try_acquire_owned().ok() else {notice(state,msg,"Sticker tools are busy. Please try again after the current jobs finish.").await;return Ok(true);};
    if cmd=="getvideo" {
        let Some(animation)=reply.animation() else {notice(state,msg,"Reply to a Telegram MP4 animation. Actual GIF transcoding is not yet available.").await;return Ok(true);};
        if animation.file.size as usize>LIMIT {notice(state,msg,"Media exceeds the 8 MiB limit.").await;return Ok(true);}
        let Ok(bytes)=download(bot,animation.file.id.clone()).await else {notice(state,msg,"Could not download media within the size/time limits. No retry.").await;return Ok(true);};
        if bytes.get(4..8)!=Some(b"ftyp".as_slice()) {notice(state,msg,"This animation is not an MP4 container. GIF conversion is not yet available.").await;return Ok(true);}
        let _permit=permit;
        let result=tokio::time::timeout(Duration::from_secs(10),async {bot.send_video(msg.chat.id,InputFile::memory(bytes).file_name("animation.mp4")).await}).await;
        if !matches!(result,Ok(Ok(_))) {notice(state,msg,"Video delivery failed or is unconfirmed. Not retried.").await;}
        return Ok(true);
    }
    let Some(sticker)=reply.sticker() else {notice(state,msg,"Reply to a sticker; see /stickers.").await;return Ok(true);};
    let value=serde_json::to_value(sticker).unwrap_or_default();
    let is_video=value.get("is_video").and_then(|v|v.as_bool()).unwrap_or(false);
    let animated=value.get("is_animated").and_then(|v|v.as_bool()).unwrap_or(false);
    if cmd=="getsticker" {
        if is_video||animated {notice(state,msg,"/getsticker supports static stickers only. WebM/TGS conversion is not yet available.").await;return Ok(true);}
        if sticker.file.size as usize>LIMIT {notice(state,msg,"Sticker exceeds the 8 MiB limit.").await;return Ok(true);}
        let Ok(bytes)=download(bot,sticker.file.id.clone()).await else {notice(state,msg,"Sticker download failed or exceeded limits. No retry.").await;return Ok(true);};
        // Worker owns capacity even if its awaiting handler is cancelled.
        let converted=tokio::task::spawn_blocking(move ||{let result=to_png(bytes);(result,permit)}).await;
        let Ok((Ok(png),_permit))=converted else {notice(state,msg,"Could not decode this static sticker within image limits.").await;return Ok(true);};
        let result=tokio::time::timeout(Duration::from_secs(10),async {bot.send_document(msg.chat.id,InputFile::memory(png).file_name("sticker.png")).await}).await;
        if !matches!(result,Ok(Ok(_))) {notice(state,msg,"PNG delivery failed or is unconfirmed. Not retried.").await;}
        return Ok(true);
    }
    let _permit=permit;
    let id=escape_html(&sticker.file.id.0);
    let caption=if cmd=="stickerid" {format!("{} <b>Sticker file ID</b>\n<code>{id}</code>",pe("COPY"))}else{
        let field=|key:&str|escape_html(&value.get(key).map(|v|v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string())).unwrap_or_else(||"—".into()).chars().take(128).collect::<String>());
        format!("{} <b>Sticker details</b>\n\n<blockquote><b>Type:</b> {}\n<b>Emoji:</b> {}\n<b>Dimensions:</b> {} × {}\n<b>Bytes:</b> {}\n<b>Pack:</b> {}\n<b>Unique ID:</b> {}</blockquote>\n\n<b>File ID</b>\n<code>{id}</code>",pe("EDIT_PENCIL"),if is_video{"Video / WebM"}else if animated{"Animated / TGS"}else{"Static"},field("emoji"),field("width"),field("height"),sticker.file.size,field("set_name"),escape_html(&sticker.file.unique_id.0))
    };
    let kb=value.get("set_name").and_then(|v|v.as_str()).and_then(|name|pack_link(name,value.get("type").and_then(|v|v.as_str())==Some("custom_emoji"))).map(|url|vec![vec![pbtn_url("Open sticker pack",url,Some(BtnStyle::Primary),Some("LINK"))]]);
    let _=tokio::time::timeout(Duration::from_secs(3),state.tg_rich.send_message(msg.chat.id.0,&caption,kb.as_ref(),Some(msg.id.0),true)).await;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;
    fn message(chat:i64,protected:bool)->Message {
        serde_json::from_value(serde_json::json!({"message_id":1,"date":0,"chat":{"id":chat,"type":"supergroup","title":"Group"},"text":"test","has_protected_content":protected})).unwrap()
    }
    #[test]
    fn protected_and_cross_chat_sources_are_rejected() {
        let msg=message(-1,false);
        assert!(source_allowed(&msg,&message(-1,false)));
        assert!(!source_allowed(&msg,&message(-1,true)));
        assert!(!source_allowed(&msg,&message(-2,false)));
    }
    #[test]
    fn pack_links_are_validated_and_use_the_correct_pack_type() {
        assert_eq!(pack_link("Pack_by_bot",false).unwrap(),"https://t.me/addstickers/Pack_by_bot");
        assert_eq!(pack_link("Emoji_pack",true).unwrap(),"https://t.me/addemoji/Emoji_pack");
        for name in ["","../evil","https://evil.invalid","bad?query","bad<name>"] {assert!(pack_link(name,false).is_none());}
        assert!(pack_link(&"a".repeat(65),false).is_none());
    }
    #[tokio::test]
    async fn download_buffer_never_accepts_over_limit_bytes() {
        let mut writer=BoundedBuffer{bytes:vec![0;LIMIT-1]};
        writer.write_all(b"a").await.unwrap();
        assert!(writer.write_all(b"b").await.is_err());
        assert_eq!(writer.bytes.len(),LIMIT);
    }
    #[test]
    fn png_conversion_preserves_pixels_and_rejects_corrupt_or_oversized_images() {
        let image=image::RgbaImage::from_pixel(2,2,image::Rgba([10,20,30,40]));
        let mut bytes=Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image).write_to(&mut bytes,image::ImageFormat::Png).unwrap();
        let png=to_png(bytes.into_inner()).unwrap();
        assert_eq!(&png[..8],b"\x89PNG\r\n\x1a\n");
        assert_eq!(image::load_from_memory(&png).unwrap().to_rgba8().get_pixel(0,0).0,[10,20,30,40]);
        assert!(to_png(b"not media".to_vec()).is_err());
        let wide=image::DynamicImage::new_rgba8(513,1);
        let mut bytes=Cursor::new(Vec::new());wide.write_to(&mut bytes,image::ImageFormat::Png).unwrap();
        assert!(to_png(bytes.into_inner()).is_err());
    }
}
