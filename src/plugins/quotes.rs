//! Local quote stickers, bounded animation and labelled requested attribution; no external quote API.
use crate::{core::AppState,utils::thumbnails::{draw_text,measure_text_width}};
use ab_glyph::{Font,FontRef};
use image::{Rgba,RgbaImage,DynamicImage,ImageFormat};
use once_cell::sync::Lazy;
use std::{sync::Arc,io::Cursor,time::Duration};
use teloxide::{prelude::*,types::InputFile};
use crate::utils::quote_media::{self,Effect};
pub const MAX_TEXT:usize=600;
static SLOTS:Lazy<Arc<tokio::sync::Semaphore>>=Lazy::new(||Arc::new(tokio::sync::Semaphore::new(2)));
pub const HELP:&str="<b>💬 Quotly</b>\nTurn a replied-to message into a sticker.\n\n<b>Quick start</b>\n<code>/q</code> · classic quote\n<code>/q blue</code> · choose a background\n<code>/q -bounce</code> · animated quote\n<code>/q -reply</code> · include available reply context\n\n<b>Make it yours</b>\n<code>/q -bg #202638 -color white -size 26 -bold</code>\nColors: black, white, blue, red, green, purple, pink, random, #RRGGBB.\nEffects: -slide, -fade, -pop, -bounce. -anim still works.\n<code>/q -img URL</code> · image frame (direct HTTPS on iili.io, files.catbox.moe or raw.githubusercontent.com; no redirects/queries)\n<code>/q @username</code> · requested attribution, visibly unverified; source stays visible\n\n<b>Owner custom text</b>\n<code>/qt -bg black -bold -- Your text here</code>\nAlso accepts -color, -size, -img, -u @username and effects. Custom text is labelled.\n\n<i>Reply to text/captions. Up to 600 characters; font auto-fits from the selected 16–28 size down to 16. Two jobs at once. Protected/cross-chat content and unsupported scripts/emoji are refused, never silently stripped. Animations need ffmpeg/libvpx-vp9. Use /q help anytime.</i>";
#[derive(Clone,Debug,PartialEq)]
struct Options {bg:[u8;3],fg:Option<[u8;3]>,size:u8,bold:bool,include_reply:bool,image:Option<String>,attribution:Option<String>,animation:Option<Effect>}
impl Default for Options {fn default()->Self{Self{bg:[24,28,40],fg:None,size:22,bold:false,include_reply:false,image:None,attribution:None,animation:None}}}
fn parse_color(value:&str)->Result<[u8;3],&'static str> {
    let colors=[[24,28,40],[80,30,100],[15,65,100],[80,20,40],[20,70,45]];
    match value.to_ascii_lowercase().as_str() {
        "random"=>Ok(colors[rand::random::<usize>()%colors.len()]),
        "black"=>Ok([0,0,0]),"white"=>Ok([255,255,255]),"blue"=>Ok([20,65,140]),
        "red"=>Ok([140,30,35]),"green"=>Ok([20,95,55]),"purple"=>Ok([85,35,120]),"pink"=>Ok([170,45,100]),
        _ if value.len()==7 && value.starts_with('#') && value[1..].bytes().all(|c|c.is_ascii_hexdigit())=>{
            let hex=u32::from_str_radix(&value[1..],16).map_err(|_|"Invalid color")?;
            Ok([(hex>>16) as u8,(hex>>8) as u8,hex as u8])
        },
        _=>Err("Use a named color, random, or #RRGGBB"),
    }
}
fn username(value:&str)->Result<String,&'static str> {
    let name=value.strip_prefix('@').ok_or("Use @username for requested attribution")?;
    if name.is_empty() || name.len()>32 || !name.as_bytes()[0].is_ascii_alphabetic() || !name.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_') {
        return Err("Invalid requested username");
    }
    Ok(value.to_string())
}
fn effect(word:&str)->Option<Effect> {
    match word {"-slide"=>Some(Effect::Slide),"-fade"=>Some(Effect::Fade),"-pop"=>Some(Effect::Pop),"-bounce"=>Some(Effect::Bounce),_=>None}
}
fn parse_q(args:&str)->Result<Options,&'static str> {
    if args.len()>1024 {return Err("Too many options");}
    let mut options=Options::default();let mut color=false;let mut anim=false;let mut style=None;
    let mut words=args.split_whitespace();
    let mut seen=std::collections::HashSet::new();
    while let Some(word)=words.next() {
        if word.starts_with('-') && !seen.insert(word){return Err("Duplicate quote option");}
        match word {
            "r"|"-reply" if !options.include_reply=>options.include_reply=true,
            "-anim" if !anim=>anim=true,
            "-bg" if !color=>{options.bg=parse_color(words.next().ok_or("Missing background color")?)?;color=true;},
            "-color"=>options.fg=Some(parse_color(words.next().ok_or("Missing text color")?)?),
            "-size"=>options.size=parse_size(words.next().ok_or("Missing font size")?)?,
            "-bold"=>options.bold=true,
            "-img" if options.image.is_none()=>{let url=words.next().ok_or("Missing image URL")?;quote_media::image_url(url)?;options.image=Some(url.into());},
            _ if effect(word).is_some() && style.is_none()=>style=effect(word),
            _ if word.starts_with('@') && options.attribution.is_none()=>options.attribution=Some(username(word)?),
            _ if !color && !word.starts_with('-') && word!="r"=>{options.bg=parse_color(word)?;color=true;},
            _=>return Err("Unsupported option or duplicate quote option"),
        }
    }
    if anim || style.is_some() {options.animation=Some(style.unwrap_or(Effect::Fade));}
    Ok(options)
}
fn parse_qt(args:&str)->Result<(Options,String),&'static str> {
    if args.len()>4096 {return Err("Custom quote is too long");}
    let mut options=Options::default();let mut text=Vec::new();let mut words=args.split_whitespace();
    let mut seen=std::collections::HashSet::new();let mut style=None;
    while let Some(word)=words.next() {
        if word=="--" {text.extend(words);break;}
        if word.starts_with('-') {
            if !seen.insert(word) {return Err("Duplicate option");}
            match word {
                "-bg"=>options.bg=parse_color(words.next().ok_or("Missing background color")?)?,
                "-color"=>options.fg=Some(parse_color(words.next().ok_or("Missing text color")?)?),
                "-size"=>options.size=parse_size(words.next().ok_or("Missing font size")?)?,
                "-bold"=>options.bold=true,
                "-img"=>{let url=words.next().ok_or("Missing image URL")?;quote_media::image_url(url)?;options.image=Some(url.into());},
                "-u"=>options.attribution=Some(username(words.next().ok_or("Missing requested username")?)?),
                "-anim"=>options.animation=Some(Effect::Fade),
                _ if effect(word).is_some() && style.is_none()=>style=effect(word),
                _=>return Err("Unsupported option or duplicate animation effect"),
            }
        } else {text.push(word);}
    }
    if let Some(style)=style {options.animation=Some(style);}
    let text=text.join(" ");validate_text(&text)?;Ok((options,text))
}
fn parse_size(value:&str)->Result<u8,&'static str> {
    let size=value.parse::<u8>().map_err(|_|"Font size must be a number from 16 to 28")?;
    if !(16..=28).contains(&size){return Err("Font size must be 16–28");}Ok(size)
}
fn validate_text(text:&str)->Result<(),&'static str> {
    if text.trim().is_empty() {return Err("Reply to a text or caption message");}
    if text.chars().count()>MAX_TEXT {return Err("Quote exceeds 600 characters; please select a shorter message");}
    Ok(())
}
fn supported(font:&FontRef<'_>,text:&str)->bool {
    text.chars().all(|c|c=='\n'||c=='\t'||(!c.is_control()
        && !matches!(c as u32,0x0300..=0x036f|0x0590..=0x1cff|0x1dc0..=0x1dff|0x200b..=0x200f|0x202a..=0x202e|0x2060..=0x206f|0x20d0..=0x20ff|0xfb1d..=0xfdff|0xfe00..=0xfe0f|0xfe20..=0xfe2f|0xfe70..=0xfeff)
        && font.glyph_id(c).0!=0))
}
fn lines(font:&FontRef<'_>,size:f32,text:&str,max:usize)->Result<Vec<String>,&'static str> {
    let mut out=Vec::new();
    for paragraph in text.split('\n') {
        let mut line=String::new();
        for word in paragraph.split_whitespace() {
            if measure_text_width(font,size,word)>440.0 {
                if !line.is_empty(){out.push(std::mem::take(&mut line));}
                for ch in word.chars() {
                    let candidate=format!("{line}{ch}");
                    if measure_text_width(font,size,&candidate)>440.0 {
                        if line.is_empty(){return Err("A glyph is too wide to fit");}
                        out.push(std::mem::take(&mut line));
                    }
                    line.push(ch);
                    if out.len()>max{return Err("Quote is too long to fit; please select a shorter message");}
                }
                continue;
            }
            let candidate=if line.is_empty(){word.to_string()}else{format!("{line} {word}")};
            if measure_text_width(font,size,&candidate)>440.0 {out.push(line);line=word.into();}else{line=candidate;}
            if out.len()>max {return Err("Quote is too long to fit; please select a shorter message");}
        }
        out.push(line);
        if out.len()>max {return Err("Quote is too long to fit; please select a shorter message");}
    }
    Ok(out)
}
// Fit against the actual available vertical space, including reply/attribution rows.
fn fit_body(font:&FontRef<'_>,preferred:u8,text:&str,height:f32)->Result<(f32,Vec<String>),&'static str> {
    for size in (16..=preferred).rev() {
        let step=size as f32+8.0;
        if let Ok(body)=lines(font,size as f32,text,(height/step).floor() as usize){return Ok((size as f32,body));}
    }
    Err("This quote cannot fit readably, even at size 16. Choose a shorter message or omit the reply preview.")
}
fn short_name(font:&FontRef<'_>,name:&str)->String {
    // The stable numeric provenance is always present, even for unsupported names.
    if !supported(font,name) {return "Telegram sender".into();}
    let name=name.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut shown=String::new();
    for c in name.chars().take(64) {
        if measure_text_width(font,24.0,&format!("{shown}{c}..."))>440.0 {break;}
        shown.push(c);
    }
    if shown.chars().count()<name.chars().count(){shown.push_str("...");}shown
}
fn luminance(rgb:[u8;3])->f32 {
    let linear=|c:u8|{let c=c as f32/255.0;if c<=0.04045 {c/12.92}else{((c+0.055)/1.055).powf(2.4)}};
    0.2126*linear(rgb[0])+0.7152*linear(rgb[1])+0.0722*linear(rgb[2])
}
fn foreground(bg:[u8;3],fg:Option<[u8;3]>)->Result<[u8;3],&'static str> {
    let contrast=|a:[u8;3],b:[u8;3]|{let x=luminance(a);let y=luminance(b);(x.max(y)+0.05)/(x.min(y)+0.05)};
    let fg=fg.unwrap_or_else(||if contrast(bg,[255,255,255])>=contrast(bg,[0,0,0]){[255,255,255]}else{[0,0,0]});
    if contrast(bg,fg)<4.5 {return Err("Text/background contrast is too low; choose a clearer text color");}Ok(fg)
}
#[derive(Clone)]
struct Quote {author:String,text:String,preview:Option<(String,String)>,provenance:String,custom:bool}
#[cfg(test)]
fn render(quote:Quote,options:Options)->Result<Vec<u8>,&'static str> {render_with_background(quote,options,None)}
// Rounded sticker silhouette; no remote avatar or source message data is fetched.
fn round_corners(canvas:&mut RgbaImage) {
    let radius=28i32;
    for y in 0..512i32 {for x in 0..512i32 {
        let cx=x.clamp(radius,511-radius);let cy=y.clamp(radius,511-radius);
        if (x-cx)*(x-cx)+(y-cy)*(y-cy)>radius*radius {canvas.put_pixel(x as u32,y as u32,Rgba([0,0,0,0]));}
    }}
}
fn render_with_background(quote:Quote,options:Options,background:Option<Vec<u8>>)->Result<Vec<u8>,&'static str> {
    let regular=FontRef::try_from_slice(include_bytes!("../../assets/font2.ttf")).map_err(|_|"Font unavailable")?;
    let bold=FontRef::try_from_slice(include_bytes!("../../assets/font.ttf")).map_err(|_|"Font unavailable")?;
    let font=if options.bold {&bold}else{&regular};
    validate_text(&quote.text)?;
    if !supported(font,&quote.text) {return Err("This text needs unsupported glyphs or script shaping; no text was removed. Try a simpler text message");}

    let rgb=foreground(options.bg,options.fg)?;let ink=Rgba([rgb[0],rgb[1],rgb[2],255]);
    let panel=Rgba([options.bg[0],options.bg[1],options.bg[2],255]);
    let image_frame=background.is_some();
    let mut canvas=if let Some(bytes)=background {
        let mut canvas=quote_media::decode_background(bytes)?;
        for y in 12..504 {for x in 20..492 {canvas.put_pixel(x,y,panel);}}
        canvas
    }else{RgbaImage::from_pixel(512,512,panel)};
    draw_text(&mut canvas,&bold,14.0,36.0,22.0,if quote.custom{"CUSTOM QUOTE"}else{"MESSAGE QUOTE"},ink);
    draw_text(&mut canvas,&bold,24.0,36.0,52.0,&short_name(&bold,&quote.author),ink);
    if !image_frame {round_corners(&mut canvas);}
    let mut y=102.0;
    if let Some(ref name)=options.attribution {
        let label=format!("Requested attribution: {name} (unverified)");
        let mut label_size=12.0;
        while measure_text_width(&regular,label_size,&label)>440.0 && label_size>8.0 {label_size-=0.5;}
        if measure_text_width(&regular,label_size,&label)>440.0 {return Err("Requested attribution label is too wide");}
        draw_text(&mut canvas,&regular,label_size,36.0,86.0,&label,ink);
        y=112.0;
    }
    let has_preview=quote.preview.is_some();
    if let Some((author,text))=quote.preview {
        validate_text(&text)?;
        if !supported(&regular,&text) {return Err("Reply preview has unsupported glyphs or script shaping");}
        let preview=lines(&regular,16.0,&text,2)?;
        draw_text(&mut canvas,&bold,16.0,36.0,y,&short_name(&bold,&author),ink);y+=22.0;
        for line in preview {draw_text(&mut canvas,&regular,16.0,36.0,y,&line,ink);y+=20.0;}
        y=if options.attribution.is_some(){194.0}else{184.0};
    }
    let (size,body)=fit_body(font,options.size,&quote.text,450.0-y)?;
    let step=size+8.0;
    if !has_preview {y+=((450.0-y)-body.len() as f32*step).max(0.0)/2.0;}
    for line in body {draw_text(&mut canvas,font,size,36.0,y,&line,ink);y+=step;}
    draw_text(&mut canvas,&regular,12.0,36.0,464.0,&quote.provenance,ink);
    draw_text(&mut canvas,&regular,11.0,36.0,486.0,"Chisa / rendered quote / not identity verification",ink);
    let mut png=Cursor::new(Vec::new());DynamicImage::ImageRgba8(canvas).write_to(&mut png,ImageFormat::Png).map_err(|_|"Could not encode quote")?;
    let bytes=png.into_inner();if bytes.len()>512*1024 {return Err("Sticker output exceeds size limit");}Ok(bytes)
}
fn message_text(msg:&Message)->Option<String> {msg.text().or_else(||msg.caption()).map(str::to_string)}
fn author(msg:&Message)->(String,String) {
    if let Some(chat)=msg.sender_chat.as_ref() {(chat.title().unwrap_or("Telegram chat").into(),format!("Chat {} / message {}",chat.id.0,msg.id.0))}
    else if let Some(user)=msg.from.as_ref() {(user.full_name(),format!("User {} / message {}",user.id.0,msg.id.0))}
    else {("Unknown sender".into(),format!("Unknown sender / message {}",msg.id.0))}
}
fn source_quote(msg:&Message,source:&Message,include_reply:bool)->Result<Quote,&'static str> {
    if !crate::plugins::stickers::source_allowed(msg,source){return Err("Protected/cross-chat messages cannot be quoted");}
    let text=message_text(source).ok_or("This local renderer supports text and captions, not media-only messages")?;
    validate_text(&text)?;
    let (name,provenance)=author(source);
    let preview=if include_reply {
        let reply=source.reply_to_message().ok_or("No replied-to text is available. Telegram often omits nested replies; try /q without r")?;
        if !crate::plugins::stickers::source_allowed(msg,reply){return Err("Protected/cross-chat reply previews are refused");}
        let text=message_text(reply).ok_or("The reply preview has no text or caption")?;
        validate_text(&text)?;Some((author(reply).0,text))
    }else{None};
    Ok(Quote{author:name,text,preview,provenance,custom:false})
}
async fn notice(state:&Arc<AppState>,msg:&Message,text:&str) {
    let text=format!("<b>💬 Quotly</b>\n\n{}\n\nSee /quotly for examples.",crate::utils::premium_emoji::escape_html(text));
    let _=tokio::time::timeout(Duration::from_secs(3),state.tg_rich.send_message(msg.chat.id.0,&text,None,Some(msg.id.0),true)).await;
}
pub async fn handle(bot:&Bot,msg:&Message,state:&Arc<AppState>,cmd:&str,args:&str)->ResponseResult<bool> {
    if !matches!(cmd,"q"|"qt"|"quotly") {return Ok(false);}
    if cmd=="quotly" || matches!(args.trim(),"help"|"-h"|"--help") {let _=state.tg_rich.send_message(msg.chat.id.0,HELP,None,Some(msg.id.0),true).await;return Ok(true);}
    let job=if cmd=="qt" {
        let uid=msg.from.as_ref().map(|user|user.id.0).unwrap_or(0);
        if uid==0 || !state.config.owner_ids.contains(&uid) {notice(state,msg,"Only configured bot owners can create custom quotes.").await;return Ok(true);}
        let (options,text)=match parse_qt(args){Ok(job)=>job,Err(error)=>{notice(state,msg,error).await;return Ok(true);}};
        (Quote{author:"Custom text".into(),text,preview:None,provenance:format!("Created by bot owner {uid}"),custom:true},options)
    }else{
        let options=match parse_q(args){Ok(options)=>options,Err(error)=>{notice(state,msg,error).await;return Ok(true);}};
        let Some(source)=msg.reply_to_message() else {notice(state,msg,"Reply to a text/caption message. See /quotly.").await;return Ok(true);};
        let quote=match source_quote(msg,source,options.include_reply) {
            Ok(quote)=>quote,Err(error)=>{notice(state,msg,error).await;return Ok(true);},
        };
        (quote,options)
    };
    let Ok(permit)=Arc::clone(&SLOTS).try_acquire_owned() else {notice(state,msg,"Quote rendering is busy; please try again shortly.").await;return Ok(true);};
    let background=if let Some(ref url)=job.1.image {
        match quote_media::background(url).await {Ok(bytes)=>Some(bytes),Err(error)=>{notice(state,msg,error).await;return Ok(true);}}
    }else{None};
    let animation=job.1.animation;
    let result=tokio::task::spawn_blocking(move ||{let png=render_with_background(job.0,job.1,background);(png,permit)}).await;
    let (bytes,_permit)=match result {
        Ok((Ok(bytes),permit))=>(bytes,permit),
        Ok((Err(error),_))=>{notice(state,msg,error).await;return Ok(true);},
        Err(_)=>{notice(state,msg,"Quote renderer failed; no automatic retry.").await;return Ok(true);},
    };
    let (bytes,name)=if let Some(effect)=animation {
        match quote_media::animate(bytes,effect).await {Ok(bytes)=>(bytes,"quote.webm"),Err(error)=>{notice(state,msg,error).await;return Ok(true);}}
    }else{(bytes,"quote.png")};
    let sent=tokio::time::timeout(Duration::from_secs(10),async{bot.send_sticker(msg.chat.id,InputFile::memory(bytes).file_name(name)).await}).await;
    if !matches!(sent,Ok(Ok(_))){notice(state,msg,"Quote delivery failed or is unconfirmed; not retried.").await;}
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn message(chat:i64,text:&str,protected:bool,reply:Option<serde_json::Value>)->Message {
        let mut value=serde_json::json!({"message_id":3,"date":0,"chat":{"id":chat,"type":"supergroup","title":"Group"},
            "from":{"id":7,"is_bot":false,"first_name":"Actual Sender"},"text":text,"has_protected_content":protected});
        if let Some(reply)=reply {value["reply_to_message"]=reply;}
        serde_json::from_value(value).unwrap()
    }
    #[test]
    fn quote_builder_uses_actual_sender_and_refuses_protected_nested_content() {
        let msg=message(-1,"/q",false,None);
        let source=message(-1,"literal <b>text</b>",false,None);
        let quote=source_quote(&msg,&source,false).unwrap();
        assert_eq!(quote.author,"Actual Sender");assert_eq!(quote.text,"literal <b>text</b>");
        assert_eq!(quote.provenance,"User 7 / message 3");assert!(!quote.custom);
        assert!(source_quote(&msg,&source,true).is_err());
        assert!(source_quote(&msg,&message(-1,"secret",true,None),false).is_err());
        assert!(source_quote(&msg,&message(-2,"other chat",false,None),false).is_err());
        let protected=serde_json::to_value(message(-1,"secret",true,None)).unwrap();
        let source=message(-1,"body",false,Some(protected));
        assert!(source_quote(&msg,&source,true).is_err());
        assert!(source_quote(&msg,&source,false).is_ok());
        let prior=serde_json::to_value(message(-1,"prior",false,None)).unwrap();
        let source=message(-1,"body",false,Some(prior));
        assert_eq!(source_quote(&msg,&source,true).unwrap().preview.unwrap().1,"prior");
    }
    #[test]
    fn colors_options_and_owner_text_are_strictly_bounded() {
        assert_eq!(parse_color("#FF5733"),Ok([255,87,51]));
        assert_eq!(parse_color("white"),Ok([255,255,255]));
        for color in ["#fff","#GG0000","https://host.invalid","@user"] {assert!(parse_color(color).is_err());}
        let options=parse_q("r blue").unwrap();assert!(options.include_reply);assert_eq!(options.bg,[20,65,140]);
        assert!(parse_q("blue red").is_err());assert!(parse_q("r r").is_err());
        for args in ["-img https://host.invalid","@bad<user>"] {assert!(parse_q(args).is_err());}
        let (options,text)=parse_qt("hello world -bg white -color black -size 28 -bold").unwrap();
        assert_eq!(text,"hello world");assert_eq!(options.size,28);assert!(options.bold);
        for args in ["","text -u bad<user>","text -img x","text -size 255","text -size -1","text -bg","text -bold -bold"] {
            assert!(parse_qt(args).is_err(),"{args}");
        }
        assert!(validate_text(&"a".repeat(MAX_TEXT+1)).is_err());
        assert!(foreground([0,0,0],Some([0,0,0])).is_err());
        assert_eq!(foreground([255,255,255],None).unwrap(),[0,0,0]);
    }
    #[test]
    fn completed_options_parse_without_silently_changing_attribution_or_effect() {
        for (flag,effect) in [("-slide",Effect::Slide),("-fade",Effect::Fade),("-pop",Effect::Pop),("-bounce",Effect::Bounce)] {
            let options=parse_q(&format!("r #FF5733 -anim {flag} @Person")).unwrap();
            assert_eq!(options.animation,Some(effect));assert_eq!(options.attribution.as_deref(),Some("@Person"));
            assert!(options.include_reply);
        }
        assert_eq!(parse_q("-anim").unwrap().animation,Some(Effect::Fade));
        assert!(parse_q("-anim -fade -pop").is_err());
        assert!(parse_q("-img https://iili.io/picture.png").is_ok());
        let (options,text)=parse_qt("Custom text -u @Person -img https://iili.io/picture.png -anim -bounce").unwrap();
        assert_eq!(text,"Custom text");assert_eq!(options.animation,Some(Effect::Bounce));
        assert_eq!(options.attribution.as_deref(),Some("@Person"));
        assert!(parse_qt("text -img https://127.0.0.1/private").is_err());
        assert!(parse_q("@Person @Other").is_err());
    }
    #[test]
    fn background_frame_preserves_readable_panel_and_unverified_attribution_fits() {
        let mut image=Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(RgbaImage::from_pixel(20,20,Rgba([230,20,30,255])))
            .write_to(&mut image,ImageFormat::Png).unwrap();
        let mut options=Options::default();options.attribution=Some(format!("@{}","W".repeat(32)));
        let png=render_with_background(quote(),options,Some(image.into_inner())).unwrap();
        let decoded=image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(decoded.get_pixel(0,0).0,[230,20,30,255]);
        assert_eq!(decoded.get_pixel(25,30).0,[24,28,40,255]);
    }
    #[test]
    fn long_tokens_wrap_without_losing_characters() {
        let font=FontRef::try_from_slice(include_bytes!("../../assets/font2.ttf")).unwrap();
        let text="W".repeat(100);
        let wrapped=lines(&font,22.0,&text,20).unwrap();
        assert_eq!(wrapped.concat(),text);
        assert!(wrapped.iter().all(|line|measure_text_width(&font,22.0,line)<=440.0));
        assert!(fit_body(&font,28,&"word ".repeat(80),338.0).unwrap().0<28.0);
        assert!(fit_body(&font,22,&"W".repeat(600),100.0).is_err());
    }
    #[test]
    fn styles_are_consistent_and_literal_text_is_not_parsed_as_flags() {
        let q=parse_q("-bg white -color black -size 26 -bold -reply -bounce").unwrap();
        assert_eq!(q.size,26);assert!(q.bold&&q.include_reply);
        assert_eq!(q.animation,Some(Effect::Bounce));
        assert_eq!(parse_q("-fade").unwrap().animation,Some(Effect::Fade));
        assert!(parse_q("blue -bg red").is_err());
        assert!(parse_q("-size 18 -size 20").is_err());
        assert!(parse_q("-reply r").is_err());
        let (opts,text)=parse_qt("-bg white -- hello -not-a-flag").unwrap();
        assert_eq!(opts.bg,[255,255,255]);assert_eq!(text,"hello -not-a-flag");
    }
    fn quote()->Quote {Quote{author:"Alice".into(),text:"Hello from a local quote.".into(),preview:None,provenance:"User 7 / message 3".into(),custom:false}}
    #[test]
    fn renderer_produces_512px_static_png_without_clipping() {
        let bytes=render(quote(),Options::default()).unwrap();
        assert_eq!(&bytes[..8],b"\x89PNG\r\n\x1a\n");assert!(bytes.len()<512*1024);
        let decoded=image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(),(512,512));
        assert_eq!(decoded.get_pixel(0,0).0,[0,0,0,0]);
        assert_eq!(decoded.get_pixel(256,0).0,[24,28,40,255]);
        assert!(decoded.pixels().any(|p|p.0!=[24,28,40,255]));
        let mut source=quote();source.preview=Some(("Bob".into(),"Earlier message".into()));
        assert!(render(source,parse_q("r #FFFFFF").unwrap()).is_ok());
        let mut source=quote();source.text="W".repeat(600);assert!(render(source,Options::default()).is_err());
        let mut source=quote();source.text="hello\u{202e}hidden".into();assert!(render(source,Options::default()).is_err());
    }
    #[test]
    fn paragraph_wrap_preserves_words_and_rejects_overflow() {
        let font=FontRef::try_from_slice(include_bytes!("../../assets/font2.ttf")).unwrap();
        let text="This text is wrapped locally and has enough words to span more than one line.";
        let wrapped=lines(&font,22.0,text,20).unwrap();
        assert_eq!(wrapped.join(" "),text);
        assert!(wrapped.iter().all(|line|measure_text_width(&font,22.0,line)<=440.0));
        assert!(lines(&font,22.0,"a\nb\nc",2).is_err());
        assert_eq!(lines(&font,22.0,"a\nb",2).unwrap(),vec!["a","b"]);
    }
}
