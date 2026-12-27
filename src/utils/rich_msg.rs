//! Telegram Bot API 9.4+ rich message & styled custom-emoji inline button client.
//!
//! 1:1 port of `AoiMusic/utils/rich_msg.py`:
//! - Inline buttons with `style` (`"primary"` blue, `"success"` green, `"danger"` red)
//!   and `icon_custom_emoji_id` from the Musiciconis 150-emoji registry.
//! - Icon-only buttons using `BLANK_BTN_TEXT` (`\u{2060}`) so only the custom emoji renders.
//! - Direct Bot API `sendMessage`, `sendPhoto` (URL or local PNG), `editMessageText`,
//!   `editMessageCaption`, `editMessageReplyMarkup`, `deleteMessage`, `answerCallbackQuery`,
//!   and `getUserProfilePhotos`/`getFile` for caching the bot's own avatar.

use crate::utils::image_download::read_image_response;
use crate::utils::premium_emoji::{emoji_id, fallback_for_id, normalize_emoji_html, premium_enabled, BLANK_BTN_TEXT};
use anyhow::{anyhow, Result};
use dashmap::DashMap;
use once_cell::sync::Lazy;
use regex::Regex;
use reqwest::multipart;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use tracing::{debug, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BtnStyle {
    Primary,
    Success,
    Danger,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RichBtn {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<BtnStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_custom_emoji_id: Option<String>,
}

pub type RichKeyboard = Vec<Vec<RichBtn>>;

/// Build a styled callback button with optional Musiciconis custom emoji icon.
pub fn pbtn(
    text: impl Into<String>,
    callback_data: impl Into<String>,
    style: Option<BtnStyle>,
    emoji_key: Option<&str>,
) -> RichBtn {
    let icon = emoji_key.and_then(emoji_id).map(str::to_string);
    RichBtn {
        text: text.into(),
        callback_data: Some(callback_data.into()),
        url: None,
        style,
        icon_custom_emoji_id: icon,
    }
}

/// Build an icon-only button (`text = "\u{2060}"`) with Bot API 9.4 `icon_custom_emoji_id`.
pub fn pbtn_icon(
    callback_data: impl Into<String>,
    style: Option<BtnStyle>,
    emoji_key: &str,
) -> RichBtn {
    let icon = emoji_id(emoji_key).map(str::to_string);
    RichBtn {
        text: BLANK_BTN_TEXT.to_string(),
        callback_data: Some(callback_data.into()),
        url: None,
        style,
        icon_custom_emoji_id: icon,
    }
}

/// Build a styled URL button with optional Musiciconis custom emoji icon.
pub fn pbtn_url(
    text: impl Into<String>,
    url: impl Into<String>,
    style: Option<BtnStyle>,
    emoji_key: Option<&str>,
) -> RichBtn {
    let icon = emoji_key.and_then(emoji_id).map(str::to_string);
    RichBtn {
        text: text.into(),
        callback_data: None,
        url: Some(url.into()),
        style,
        icon_custom_emoji_id: icon,
    }
}

/// Build a styled user-profile button (`tg://user?id=<id>`).
pub fn pbtn_user(
    text: impl Into<String>,
    user_id: u64,
    style: Option<BtnStyle>,
    emoji_key: Option<&str>,
) -> RichBtn {
    pbtn_url(text, format!("tg://user?id={user_id}"), style, emoji_key)
}

/// Convert a `RichKeyboard` into a Telegram Bot API `reply_markup` JSON object.
pub fn keyboard_to_json(rows: &RichKeyboard) -> Value {
    keyboard_to_json_mode(rows, premium_enabled())
}

fn keyboard_to_json_mode(rows: &RichKeyboard, premium: bool) -> Value {
    let mut rows = rows.clone();
    if !premium {
        for row in &mut rows {
            for button in row {
                if let Some(id) = button.icon_custom_emoji_id.as_deref() {
                    let fallback = fallback_for_id(id);
                    button.text = if button.text.trim().is_empty() || button.text == BLANK_BTN_TEXT {
                        fallback.to_string()
                    } else {
                        format!("{fallback} {}", button.text)
                    };
                } else if button.text.trim().is_empty() || button.text == BLANK_BTN_TEXT {
                    button.text = "🎵".to_string();
                }
                button.icon_custom_emoji_id = None;
            }
        }
    }
    json!({ "inline_keyboard": rows })
}

/// Format a Python-style `{0}`, `{1}`, `{}` template string from `strings/langs/*.yml`.
pub fn format_lang(template: &str, args: &[&str]) -> String {
    // Scan the template only. User-controlled names/titles/reasons may contain
    // placeholder-shaped text and must never be interpreted as another template.
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    let mut sequential = 0usize;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let Some(close) = rest.find('}') else { break; };
        let key = &rest[1..close];
        let index = if key.is_empty() {
            let index = sequential;
            sequential = sequential.saturating_add(1);
            Some(index)
        } else if key.bytes().all(|b| b.is_ascii_digit())
            && (key == "0" || !key.starts_with('0')) {
            key.parse::<usize>().ok()
        } else {
            None
        };
        match index.and_then(|index| args.get(index)) {
            Some(arg) => out.push_str(arg),
            None => out.push_str(&rest[..=close]),
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

static RE_MD_LINK: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\[([^\]]+)\]\((https?://[^)\s]+|tg://[^)\s]+)\)").unwrap());
static RE_MD_BOLD: Lazy<Regex> = Lazy::new(|| Regex::new(r"\*\*([^*]+)\*\*").unwrap());
static RE_MD_ITALIC: Lazy<Regex> = Lazy::new(|| Regex::new(r"__([^_]+)__").unwrap());
static RE_MD_CODE: Lazy<Regex> = Lazy::new(|| Regex::new(r"`([^`]+)`").unwrap());

/// Convert legacy Markdown (`**bold**`, `__italic__`, `` `code` ``, `[text](url)`)
/// used in `strings/langs/*.yml` into Telegram HTML while preserving existing HTML tags.
pub fn rich_md(input: &str) -> String {
    let s = RE_MD_LINK.replace_all(input, "<a href=\"$2\">$1</a>");
    let s = RE_MD_BOLD.replace_all(&s, "<b>$1</b>");
    let s = RE_MD_ITALIC.replace_all(&s, "<i>$1</i>");
    let s = RE_MD_CODE.replace_all(&s, "<code>$1</code>");
    normalize_emoji_html(&s)
}

/// Truncate HTML to `limit` chars without breaking tags or entities:
/// open tags are closed in reverse order and room is reserved for the
/// closing tags plus the ellipsis, so the result is always valid HTML
/// within the limit (Telegram caption limit is 1024).
pub fn truncate_html(html: &str, limit: usize) -> String {
    // Run even for short captions: bundled translations may contain raw tags.
    let normalized = normalize_emoji_html(html);
    let promoted = crate::utils::premium_emoji::promote_emoji_html(&normalized);
    let quoted = crate::utils::ui_cards::blockquote_html(&promoted);
    let html = quoted.as_str();
    if html.chars().count() <= limit {
        return html.to_string();
    }
    if limit == 0 {
        return String::new();
    }
    // Tokenize into tags / entities / single chars.
    let chars: Vec<char> = html.chars().collect();
    let mut tokens: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '<' {
            // Scan to '>' respecting quoted attribute values.
            let mut j = i + 1;
            let mut quote: Option<char> = None;
            while j < chars.len() {
                match quote {
                    Some(q) if chars[j] == q => quote = None,
                    Some(_) => {}
                    None if chars[j] == '"' || chars[j] == '\'' => quote = Some(chars[j]),
                    None if chars[j] == '>' => break,
                    None => {}
                }
                j += 1;
            }
            if j < chars.len() {
                tokens.push(chars[i..=j].iter().collect());
                i = j + 1;
                continue;
            }
            tokens.push(chars[i].to_string());
            i += 1;
        } else if chars[i] == '&' {
            // Entity: &name; / &#123; / &#x1F600; (bounded scan).
            let mut j = i + 1;
            while j < chars.len() && j - i <= 10 && (chars[j].is_ascii_alphanumeric() || chars[j] == '#') {
                j += 1;
            }
            if j < chars.len() && chars[j] == ';' && j > i + 1 {
                tokens.push(chars[i..=j].iter().collect());
                i = j + 1;
            } else {
                tokens.push(chars[i].to_string());
                i += 1;
            }
        } else {
            tokens.push(chars[i].to_string());
            i += 1;
        }
    }

    fn tag_name(tok: &str) -> Option<(bool, String, bool)> {
        // (is_closing, lowercase name, self_closing)
        let inner = tok.strip_prefix('<')?.strip_suffix('>')?;
        let inner = inner.trim();
        if inner.starts_with('!') || inner.starts_with('?') {
            return None;
        }
        let (closing, rest) = match inner.strip_prefix('/') {
            Some(r) => (true, r.trim_start()),
            None => (false, inner),
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>()
            .to_ascii_lowercase();
        if name.is_empty() {
            return None;
        }
        Some((closing, name, inner.ends_with('/')))
    }
    const VOID_TAGS: &[&str] = &["br", "hr", "img", "input", "meta", "link"];

    let mut out = String::new();
    let mut out_len = 0usize;
    let mut stack: Vec<String> = Vec::new();
    let closing_len = |stack: &[String]| -> usize {
        stack.iter().map(|n| n.chars().count() + 3).sum()
    };
    for tok in &tokens {
        let tok_len = tok.chars().count();
        match tag_name(tok) {
            Some((true, name, _)) => {
                // Closing tag: only keep if it closes something open.
                if let Some(pos) = stack.iter().rposition(|n| n == &name) {
                    // Reserve: ellipsis + closers for tags below this one.
                    let reserve = 1 + closing_len(&stack[..pos]);
                    if out_len + tok_len + reserve > limit {
                        break;
                    }
                    out.push_str(tok);
                    out_len += tok_len;
                    stack.truncate(pos);
                }
                // Unmatched closer: drop it (would be invalid HTML).
            }
            Some((false, name, self_closing)) => {
                let opens = !self_closing && !VOID_TAGS.contains(&name.as_str());
                let reserve = 1 + closing_len(&stack) + if opens { name.chars().count() + 3 } else { 0 };
                if out_len + tok_len + reserve > limit {
                    break;
                }
                out.push_str(tok);
                out_len += tok_len;
                if opens {
                    stack.push(name);
                }
            }
            None => {
                let reserve = 1 + closing_len(&stack);
                if out_len + tok_len + reserve > limit {
                    break;
                }
                out.push_str(tok);
                out_len += tok_len;
            }
        }
    }
    out.push('…');
    for name in stack.iter().rev() {
        out.push_str(&format!("</{name}>"));
    }
    out
}

/// Host part of a URL for logging (never logs path/query, which may
/// carry signed tokens).
fn url_host(url: &str) -> &str {
    let rest = url.split("://").nth(1).unwrap_or(url);
    rest.split(['/', '?', '#']).next().unwrap_or("")
}

#[derive(Clone)]
pub struct TgRichClient {
    http: reqwest::Client,
    api_base: String,
    file_base: String,
    msg_is_photo: Arc<DashMap<(i64, i32), bool>>,
    /// photo URL -> Telegram file_id, so repeat sends skip the host.
    photo_file_ids: Arc<DashMap<String, String>>,
}

/// Never turn missing, malformed or overflowing acknowledgements into success.
fn acknowledged_message_id(result: &Value) -> Result<i32> {
    result.get("message_id").and_then(Value::as_i64)
        .and_then(|id| i32::try_from(id).ok()).filter(|id| *id > 0)
        .ok_or_else(|| anyhow!("Telegram message acknowledgement missing or invalid; delivery uncertain"))
}

impl TgRichClient {
    pub fn new(bot_token: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .build()
            .expect("build reqwest client");
        let api_base = format!("https://api.telegram.org/bot{bot_token}");
        let file_base = format!("https://api.telegram.org/file/bot{bot_token}");
        Self {
            http,
            api_base,
            file_base,
            msg_is_photo: Arc::new(DashMap::new()),
            photo_file_ids: Arc::new(DashMap::new()),
        }
    }

    fn track_photo(&self, chat_id: i64, message_id: i32, is_photo: bool) {
        if self.msg_is_photo.len() > 4096 {
            self.msg_is_photo.clear();
        }
        self.msg_is_photo.insert((chat_id, message_id), is_photo);
    }

    pub fn mark_is_photo(&self, chat_id: i64, message_id: i32, is_photo: bool) {
        self.track_photo(chat_id, message_id, is_photo);
    }

    async fn post_json(&self, method: &str, payload: &Value) -> Result<Value> {
        let url = format!("{}/{method}", self.api_base);
        let resp = self.http.post(&url).json(payload).send().await.map_err(|e| anyhow!("telegram request failed: {}", e.without_url()))?;
        let val: Value = resp.json().await.map_err(|e| anyhow!("telegram response parse failed: {}", e.without_url()))?;
        if val.get("ok").and_then(Value::as_bool) == Some(true) {
            Ok(val.get("result").cloned().unwrap_or(Value::Null))
        } else {
            let code = val.get("error_code").and_then(Value::as_u64).unwrap_or(0);
            // Telegram/proxies can echo request content in descriptions.
            Err(anyhow!("Telegram API {method} rejected request (code {code})"))
        }
    }

    /// Native rich HTML is a separate API from sendMessage's parse_mode HTML.
    /// Only explicit rejection triggers fallback; network/JSON errors may mean
    /// delivery succeeded and must not cause a duplicate send.
    pub async fn send_rich_card(
        &self, chat_id: i64, rich_html: &str, fallback_html: &str,
    ) -> Result<i32> {
        let payload = json!({ "chat_id": chat_id, "rich_message": { "html": rich_html } });
        let response = self.http.post(format!("{}/{}", self.api_base, "sendRichMessage"))
            .json(&payload).send().await
            .map_err(|_| anyhow!("rich card transport failed; delivery unknown"))?;
        let value: Value = response.json().await
            .map_err(|_| anyhow!("rich card response unreadable; delivery unknown"))?;
        if value.get("ok").and_then(Value::as_bool) == Some(true) {
            return value.pointer("/result/message_id").and_then(Value::as_i64)
                .and_then(|id| i32::try_from(id).ok()).filter(|id| *id > 0)
                .ok_or_else(|| anyhow!("rich card response missing message ID; delivery unknown"));
        }
        if value.get("ok").and_then(Value::as_bool) == Some(false)
            && matches!(value.get("error_code").and_then(Value::as_i64), Some(400 | 404)) {
            return self.send_message(chat_id, fallback_html, None, None, true).await;
        }
        Err(anyhow!("rich card not confirmed; no automatic fallback"))
    }

    /// Copy a same-chat saved filter source, preserving Telegram's supported entities/media.
    pub async fn copy_filter_message(&self, chat:i64, source:i32, reply:i32, keyboard:Option<&Value>)->Result<i32> {
        let mut payload=json!({"chat_id":chat,"from_chat_id":chat,"message_id":source,"reply_to_message_id":reply});
        if let Some(markup)=keyboard {payload["reply_markup"]=markup.clone();}
        let result=self.post_json("copyMessage",&payload).await?;
        acknowledged_message_id(&result)
    }

    /// One video attempt, cached by file ID after a valid acknowledgement.
    /// Only explicit API rejection allows text fallback; timeout is ambiguous.
    pub async fn send_start_video(
        &self, chat_id: i64, source: &str, caption: &str,
        keyboard: Option<&RichKeyboard>, reply_to: Option<i32>,
    ) -> Result<i32> {
        let key=format!("video:{source}");
        let video=self.photo_file_ids.get(&key).map(|entry|entry.clone()).unwrap_or_else(||source.to_string());
        let mut payload=json!({"chat_id":chat_id,"video":video,"caption":truncate_html(caption,1024),
            "parse_mode":"HTML","supports_streaming":true});
        if let Some(kb)=keyboard { payload["reply_markup"]=keyboard_to_json(kb); }
        if let Some(id)=reply_to { payload["reply_to_message_id"]=json!(id); }
        let response=self.http.post(format!("{}/{}",self.api_base,"sendVideo")).json(&payload)
            .timeout(std::time::Duration::from_secs(8)).send().await
            .map_err(|_|anyhow!("start video transport failed; delivery uncertain, not retried"))?;
        let value: Value=response.json().await
            .map_err(|_|anyhow!("start video response unreadable; delivery uncertain, not retried"))?;
        if value.get("ok").and_then(Value::as_bool)==Some(true) {
            let result=&value["result"];
            let id=acknowledged_message_id(result)?;
            self.track_photo(chat_id,id,true); // video captions use editMessageCaption too
            if let Some(fid)=result.pointer("/video/file_id").and_then(Value::as_str).filter(|id|!id.is_empty()) {
                self.photo_file_ids.insert(key,fid.to_string());
            }
            return Ok(id);
        }
        if value.get("ok").and_then(Value::as_bool)==Some(false)
            && matches!(value.get("error_code").and_then(Value::as_i64),Some(400|404)) {
            self.photo_file_ids.remove(&key);
            return self.send_message(chat_id,caption,keyboard,reply_to,true).await;
        }
        Err(anyhow!("start video not acknowledged; no automatic retry"))
    }

    pub async fn send_message(
        &self,
        chat_id: i64,
        html: &str,
        keyboard: Option<&RichKeyboard>,
        reply_to_message_id: Option<i32>,
        disable_web_page_preview: bool,
    ) -> Result<i32> {
        let mut payload = json!({
            "chat_id": chat_id,
            "text": truncate_html(html, 4096),
            "parse_mode": "HTML",
            "disable_web_page_preview": disable_web_page_preview,
        });
        if let Some(kb) = keyboard {
            payload["reply_markup"] = keyboard_to_json(kb);
        }
        if let Some(reply_id) = reply_to_message_id {
            payload["reply_to_message_id"] = json!(reply_id);
        }
        let res = self.post_json("sendMessage", &payload).await?;
        let msg_id = acknowledged_message_id(&res)?;
        self.track_photo(chat_id, msg_id, false);
        Ok(msg_id)
    }

    /// sendPhoto with `photo` = URL or file_id. Returns (message_id, file_id).
    async fn send_photo_value(
        &self,
        chat_id: i64,
        photo: &str,
        caption_html: &str,
        keyboard: Option<&RichKeyboard>,
        reply_to_message_id: Option<i32>,
    ) -> Result<(i32, Option<String>)> {
        let mut payload = json!({
            "chat_id": chat_id,
            "photo": photo,
            "caption": truncate_html(caption_html, 1024),
            "parse_mode": "HTML",
        });
        if let Some(kb) = keyboard {
            payload["reply_markup"] = keyboard_to_json(kb);
        }
        if let Some(reply_id) = reply_to_message_id {
            payload["reply_to_message_id"] = json!(reply_id);
        }
        let res = self.post_json("sendPhoto", &payload).await?;
        Ok(self.photo_result(chat_id, &res))
    }

    fn photo_result(&self, chat_id: i64, res: &Value) -> (i32, Option<String>) {
        let msg_id = res.get("message_id").and_then(Value::as_i64).unwrap_or(0) as i32;
        if msg_id > 0 {
            self.track_photo(chat_id, msg_id, true);
        }
        let file_id = res
            .get("photo")
            .and_then(Value::as_array)
            .and_then(|sizes| sizes.last())
            .and_then(|p| p.get("file_id"))
            .and_then(Value::as_str)
            .map(str::to_string);
        (msg_id, file_id)
    }

    pub async fn send_photo_url(
        &self,
        chat_id: i64,
        photo_url: &str,
        caption_html: &str,
        keyboard: Option<&RichKeyboard>,
        reply_to_message_id: Option<i32>,
    ) -> Result<i32> {
        Ok(self
            .send_photo_value(chat_id, photo_url, caption_html, keyboard, reply_to_message_id)
            .await?
            .0)
    }

    /// Send a photo by URL with a file_id cache and full retry chain:
    /// cached file_id -> URL (Telegram fetches) -> download + multipart
    /// upload. Every failure is warn!-logged (host only, no query/token).
    /// Caller falls back to a text message on Err.
    pub async fn send_photo_cached(
        &self,
        chat_id: i64,
        photo_url: &str,
        caption_html: &str,
        keyboard: Option<&RichKeyboard>,
        reply_to_message_id: Option<i32>,
    ) -> Result<i32> {
        let host = url_host(photo_url).to_string();
        if photo_url.trim().is_empty() {
            return Err(anyhow!("send_photo_cached: empty photo URL"));
        }
        // 1) Cached file_id (host-independent).
        if let Some(fid) = self.photo_file_ids.get(photo_url).map(|v| v.clone()) {
            match self
                .send_photo_value(chat_id, &fid, caption_html, keyboard, reply_to_message_id)
                .await
            {
                Ok((msg_id, _)) => return Ok(msg_id),
                Err(e) => {
                    warn!("send_photo_cached: cached file_id failed (host={host}): {e}");
                    self.photo_file_ids.remove(photo_url);
                }
            }
        }
        if photo_url.starts_with("builtin:") {
            return Err(anyhow!("unknown bundled banner"));
        }
        // 2) URL — Telegram fetches it; cache the returned file_id.
        let url_err = match self
            .send_photo_value(chat_id, photo_url, caption_html, keyboard, reply_to_message_id)
            .await
        {
            Ok((msg_id, file_id)) => {
                if let Some(fid) = file_id {
                    self.photo_file_ids.insert(photo_url.to_string(), fid);
                }
                return Ok(msg_id);
            }
            Err(e) => {
                warn!("send_photo_cached: URL send failed (host={host}): {e}");
                e
            }
        };
        // 3) Download ourselves and upload multipart (host may block
        //    Telegram's fetcher but allow us, or vice versa).
        match self.download_photo(photo_url).await {
            Ok((bytes, filename, mime)) => {
                match self
                    .send_photo_bytes(chat_id, bytes, &filename, &mime, caption_html, keyboard, reply_to_message_id)
                    .await
                {
                    Ok((msg_id, file_id)) => {
                        if let Some(fid) = file_id {
                            self.photo_file_ids.insert(photo_url.to_string(), fid);
                        }
                        Ok(msg_id)
                    }
                    Err(e) => {
                        warn!("send_photo_cached: multipart upload failed (host={host}): {e}");
                        Err(e)
                    }
                }
            }
            Err(e) => {
                warn!("send_photo_cached: photo download failed (host={host}): {e}");
                Err(url_err)
            }
        }
    }

    async fn download_photo(&self, photo_url: &str) -> Result<(Vec<u8>, String, String)> {
        let resp = self
            .http
            .get(photo_url)
            .send()
            .await
            .map_err(|e| anyhow!("photo download failed: {}", e.without_url()))?;
        if !resp.status().is_success() {
            return Err(anyhow!("photo download HTTP {}", resp.status().as_u16()));
        }
        let mime = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let bytes = read_image_response(resp, 10 * 1024 * 1024).await?;
        if bytes.len() < 256 {
            return Err(anyhow!("photo download too small ({} bytes)", bytes.len()));
        }
        let (ext, mime) = match mime.as_str() {
            "image/png" => ("png", "image/png"),
            "image/webp" => ("webp", "image/webp"),
            "image/gif" => ("gif", "image/gif"),
            _ => ("jpg", "image/jpeg"),
        };
        Ok((bytes, format!("photo.{ext}"), mime.to_string()))
    }

    #[allow(clippy::too_many_arguments)]
    async fn send_photo_bytes(
        &self,
        chat_id: i64,
        bytes: Vec<u8>,
        filename: &str,
        mime: &str,
        caption_html: &str,
        keyboard: Option<&RichKeyboard>,
        reply_to_message_id: Option<i32>,
    ) -> Result<(i32, Option<String>)> {
        let part = multipart::Part::bytes(bytes)
            .file_name(filename.to_string())
            .mime_str(mime)?;
        let mut form = multipart::Form::new()
            .text("chat_id", chat_id.to_string())
            .text("caption", truncate_html(caption_html, 1024))
            .text("parse_mode", "HTML")
            .part("photo", part);
        if let Some(kb) = keyboard {
            form = form.text("reply_markup", keyboard_to_json(kb).to_string());
        }
        if let Some(reply_id) = reply_to_message_id {
            form = form.text("reply_to_message_id", reply_id.to_string());
        }
        let url = format!("{}/sendPhoto", self.api_base);
        let resp = self.http.post(&url).multipart(form).send().await.map_err(|e| anyhow!("telegram request failed: {}", e.without_url()))?;
        let val: Value = resp.json().await.map_err(|e| anyhow!("telegram response parse failed: {}", e.without_url()))?;
        if val.get("ok").and_then(Value::as_bool) == Some(true) {
            let res = val.get("result").cloned().unwrap_or(Value::Null);
            Ok(self.photo_result(chat_id, &res))
        } else {
            let desc = val
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("sendPhoto multipart failed");
            Err(anyhow!("Telegram API sendPhoto failed: {desc}"))
        }
    }

    pub async fn send_photo_file(
        &self,
        chat_id: i64,
        file_path: &Path,
        caption_html: &str,
        keyboard: Option<&RichKeyboard>,
        reply_to_message_id: Option<i32>,
    ) -> Result<i32> {
        let bytes = tokio::fs::read(file_path).await?;
        let filename = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("card.png")
            .to_string();
        Ok(self
            .send_photo_bytes(chat_id, bytes, &filename, "image/png", caption_html, keyboard, reply_to_message_id)
            .await?
            .0)
    }

    /// Edit either a photo caption or a text message, automatically falling back
    /// to the alternate endpoint if the message type wasn't tracked yet.
    pub async fn edit_message(
        &self,
        chat_id: i64,
        message_id: i32,
        html: &str,
        keyboard: Option<&RichKeyboard>,
        hint_is_photo: Option<bool>,
    ) -> Result<()> {
        let is_photo = hint_is_photo
            .or_else(|| self.msg_is_photo.get(&(chat_id, message_id)).map(|v| *v))
            .unwrap_or(false);

        let attempt = |photo_mode: bool| {
            let mut payload = if photo_mode {
                json!({
                    "chat_id": chat_id,
                    "message_id": message_id,
                    "caption": truncate_html(html, 1024),
                    "parse_mode": "HTML",
                })
            } else {
                json!({
                    "chat_id": chat_id,
                    "message_id": message_id,
                    "text": truncate_html(html, 4096),
                    "parse_mode": "HTML",
                    "disable_web_page_preview": true,
                })
            };
            if let Some(kb) = keyboard {
                payload["reply_markup"] = keyboard_to_json(kb);
            }
            payload
        };

        let primary_method = if is_photo {
            "editMessageCaption"
        } else {
            "editMessageText"
        };
        let res = self.post_json(primary_method, &attempt(is_photo)).await;
        match res {
            Ok(_) => Ok(()),
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("message is not modified") {
                    return Ok(());
                }
                // Try the alternate endpoint once (e.g. photo message edited after restart)
                if msg.contains("there is no text in the message to edit")
                    || msg.contains("there is no caption")
                    || msg.contains("message can't be edited")
                {
                    let alt_photo = !is_photo;
                    let alt_method = if alt_photo {
                        "editMessageCaption"
                    } else {
                        "editMessageText"
                    };
                    match self.post_json(alt_method, &attempt(alt_photo)).await {
                        Ok(_) => {
                            self.track_photo(chat_id, message_id, alt_photo);
                            Ok(())
                        }
                        Err(e2) if e2.to_string().contains("message is not modified") => Ok(()),
                        Err(e2) => {
                            warn!("edit_message alt {alt_method} failed chat={chat_id} msg={message_id}: {e2}");
                            Err(e2)
                        }
                    }
                } else {
                    warn!("edit_message {primary_method} failed chat={chat_id} msg={message_id}: {e}");
                    Err(e)
                }
            }
        }
    }

    pub async fn edit_reply_markup(
        &self,
        chat_id: i64,
        message_id: i32,
        keyboard: &RichKeyboard,
    ) -> Result<()> {
        let payload = json!({
            "chat_id": chat_id,
            "message_id": message_id,
            "reply_markup": keyboard_to_json(keyboard),
        });
        match self.post_json("editMessageReplyMarkup", &payload).await {
            Ok(_) => Ok(()),
            Err(e) if e.to_string().contains("message is not modified") => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub async fn delete_message(&self, chat_id: i64, message_id: i32) -> Result<()> {
        let payload = json!({
            "chat_id": chat_id,
            "message_id": message_id,
        });
        let _ = self.post_json("deleteMessage", &payload).await;
        self.msg_is_photo.remove(&(chat_id, message_id));
        Ok(())
    }

    pub async fn answer_callback(
        &self,
        callback_query_id: &str,
        text: Option<&str>,
        show_alert: bool,
    ) -> Result<()> {
        let mut payload = json!({
            "callback_query_id": callback_query_id,
            "show_alert": show_alert,
        });
        if let Some(t) = text {
            payload["text"] = json!(t);
        }
        let _ = self.post_json("answerCallbackQuery", &payload).await;
        Ok(())
    }

    /// Download and cache the bot's own profile photo to `cache_path` (matches Python `get_bot_avatar_path`).
    pub async fn fetch_bot_avatar(&self, bot_id: u64, cache_path: &Path) -> Result<bool> {
        if cache_path.exists() {
            if let Ok(meta) = tokio::fs::metadata(cache_path).await {
                if meta.len() > 256 {
                    return Ok(true);
                }
            }
        }
        let payload = json!({
            "user_id": bot_id,
            "limit": 1,
        });
        let res = self.post_json("getUserProfilePhotos", &payload).await?;
        let file_id = res
            .pointer("/photos/0")
            .and_then(Value::as_array)
            .and_then(|sizes| sizes.last())
            .and_then(|s| s.get("file_id"))
            .and_then(Value::as_str);
        let Some(fid) = file_id else {
            return Ok(false);
        };
        let file_res = self.post_json("getFile", &json!({ "file_id": fid })).await?;
        let Some(file_path) = file_res.get("file_path").and_then(Value::as_str) else {
            return Ok(false);
        };
        let dl_url = format!("{}/{file_path}", self.file_base);
        let response = self.http.get(&dl_url).send().await
            .map_err(|e| anyhow!("avatar download failed: {}", e.without_url()))?;
        let bytes = read_image_response(response, 5 * 1024 * 1024).await?;
        if bytes.len() < 256 {
            return Ok(false);
        }
        if let Some(parent) = cache_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(cache_path, &bytes).await?;
        debug!("Cached bot avatar at {}", cache_path.display());
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn rich_fixture(replies: Vec<&'static str>) -> (TgRichClient, tokio::task::JoinHandle<Vec<String>>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let mut paths = Vec::new();
            for reply in replies {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut bytes = Vec::new();
                loop {
                    let mut chunk = [0u8; 4096];
                    let count = socket.read(&mut chunk).await.unwrap();
                    if count == 0 { break; }
                    bytes.extend_from_slice(&chunk[..count]);
                    if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                        let headers = String::from_utf8_lossy(&bytes[..end]);
                        let length = headers.lines().find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length").then(|| value.trim().parse::<usize>().ok()).flatten()
                        }).unwrap_or(0);
                        if bytes.len() >= end + 4 + length { break; }
                    }
                }
                paths.push(String::from_utf8_lossy(&bytes).lines().next().unwrap_or("").to_string());
                let wire = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", reply.len(), reply);
                socket.write_all(wire.as_bytes()).await.unwrap();
                socket.shutdown().await.unwrap();
            }
            paths
        });
        let mut client = TgRichClient::new("unused".to_string());
        client.api_base = format!("http://{address}");
        client.http = reqwest::Client::builder().no_proxy().timeout(std::time::Duration::from_secs(2)).build().unwrap();
        (client, task)
    }

    #[tokio::test]
    async fn copied_filter_requires_positive_ack_without_retry() {
        let (client,server)=rich_fixture(vec![r#"{"ok":true,"result":{"message_id":42}}"#]).await;
        assert_eq!(client.copy_filter_message(-1,10,11,None).await.unwrap(),42);
        assert_eq!(server.await.unwrap(),vec!["POST /copyMessage HTTP/1.1"]);
        let (client,server)=rich_fixture(vec![r#"{"ok":true,"result":{}}"#]).await;
        assert!(client.copy_filter_message(-1,10,11,None).await.is_err());
        assert_eq!(server.await.unwrap().len(),1);
    }

    #[tokio::test]
    async fn start_video_ack_caches_id_and_uses_caption_edits() {
        let (client,server)=rich_fixture(vec![r#"{"ok":true,"result":{"message_id":17,"video":{"file_id":"cached-video"}}}"#,
            r#"{"ok":true,"result":{"message_id":18}}"#]).await;
        assert_eq!(client.send_start_video(1,"https://example.com/start.mp4","Hello",None,None).await.unwrap(),17);
        assert_eq!(client.photo_file_ids.get("video:https://example.com/start.mp4").unwrap().as_str(),"cached-video");
        assert_eq!(*client.msg_is_photo.get(&(1,17)).unwrap(),true);
        client.send_start_video(1,"https://example.com/start.mp4","Hello",None,None).await.unwrap();
        assert_eq!(server.await.unwrap(),vec!["POST /sendVideo HTTP/1.1";2]);
    }
    #[tokio::test]
    async fn start_video_only_explicit_rejection_allows_text_fallback() {
        let (client,server)=rich_fixture(vec![r#"{"ok":false,"error_code":400}"#,
            r#"{"ok":true,"result":{"message_id":19}}"#]).await;
        assert_eq!(client.send_start_video(1,"bad","Hello",None,None).await.unwrap(),19);
        assert_eq!(server.await.unwrap(),vec!["POST /sendVideo HTTP/1.1","POST /sendMessage HTTP/1.1"]);
        for reply in [r#"{"ok":true,"result":{}}"#,r#"{"ok":false,"error_code":429}"#,"invalid"] {
            let (client,server)=rich_fixture(vec![reply]).await;
            assert!(client.send_start_video(1,"source","Hello",None,None).await.is_err());
            assert!(client.photo_file_ids.is_empty());
            assert_eq!(server.await.unwrap().len(),1);
        }
    }

    #[tokio::test]
    async fn native_rich_success_sends_once() {
        let (client, server) = rich_fixture(vec![r#"{"ok":true,"result":{"message_id":42}}"#]).await;
        assert_eq!(client.send_rich_card(1, "<h2>Title</h2><table></table>", "<b>Title</b>").await.unwrap(), 42);
        let paths = server.await.unwrap();
        assert_eq!(paths, vec!["POST /sendRichMessage HTTP/1.1"]);
    }

    #[tokio::test]
    async fn native_rich_rejection_uses_compatible_fallback() {
        let (client, server) = rich_fixture(vec![r#"{"ok":false,"error_code":404}"#, r#"{"ok":true,"result":{"message_id":43}}"#]).await;
        assert_eq!(client.send_rich_card(1, "<h2>Title</h2>", "<b>Title</b>").await.unwrap(), 43);
        assert_eq!(server.await.unwrap(), vec!["POST /sendRichMessage HTTP/1.1", "POST /sendMessage HTTP/1.1"]);
    }

    #[tokio::test]
    async fn ambiguous_response_or_permission_failure_does_not_duplicate() {
        for reply in ["not-json", r#"{"ok":false,"error_code":403}"#, r#"{"ok":true,"result":{}}"#] {
            let (client, server) = rich_fixture(vec![reply]).await;
            assert!(client.send_rich_card(1, "<h2>Title</h2>", "<b>Title</b>").await.is_err());
            assert_eq!(server.await.unwrap().len(), 1);
        }
    }

    #[tokio::test]
    async fn send_message_rejects_invalid_ack_without_retry() {
        for reply in [
            r#"{"ok":true,"result":{}}"#,
            r#"{"ok":true,"result":{"message_id":0}}"#,
            r#"{"ok":true,"result":{"message_id":-1}}"#,
            r#"{"ok":true,"result":{"message_id":4294967297}}"#,
            r#"{"ok":true,"result":{"message_id":"5"}}"#,
        ] {
            let (client, server) = rich_fixture(vec![reply]).await;
            assert!(client.send_message(1, "Welcome", None, None, true).await.is_err());
            assert!(client.msg_is_photo.is_empty());
            assert_eq!(server.await.unwrap(), vec!["POST /sendMessage HTTP/1.1"]);
        }
        let (client, server) = rich_fixture(vec![r#"{"ok":true,"result":{"message_id":17}}"#]).await;
        assert_eq!(client.send_message(1, "Welcome", None, None, true).await.unwrap(), 17);
        assert_eq!(*client.msg_is_photo.get(&(1,17)).unwrap(), false);
        assert_eq!(server.await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn api_description_cannot_leak_into_message_error() {
        let (client, server) = rich_fixture(vec![r#"{"ok":false,"error_code":403,"description":"secret-token https://private.example/query"}"#]).await;
        let error = client.send_message(1, "Hello", None, None, true).await.unwrap_err().to_string();
        assert!(error.contains("403"));
        assert!(!error.contains("secret-token"));
        assert!(!error.contains("private.example"));
        assert_eq!(server.await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn removed_bundled_banners_are_rejected_without_network_access() {
        let client=TgRichClient::new("unused".into());
        for key in ["builtin:start","builtin:help","builtin:stats","builtin:../../.env"] {
            assert!(client.send_photo_cached(1,key,"Caption",None,None).await.is_err());
        }
    }

    #[test]
    fn serializes_bot_api_94_style_and_custom_emoji() {
        let kb: RichKeyboard = vec![
            vec![pbtn_icon("ADMIN Pp|-1001", Some(BtnStyle::Primary), "PAUSE")],
            vec![pbtn("ᴄʟᴏsᴇ", "close", Some(BtnStyle::Danger), Some("CLOSE"))],
        ];
        let v = keyboard_to_json_mode(&kb, true);
        let row0 = &v["inline_keyboard"][0][0];
        assert_eq!(row0["text"], BLANK_BTN_TEXT);
        assert_eq!(row0["style"], "primary");
        assert_eq!(row0["icon_custom_emoji_id"], "5359543311897998264");
        let row1 = &v["inline_keyboard"][1][0];
        assert_eq!(row1["text"], "ᴄʟᴏsᴇ");
        assert_eq!(row1["style"], "danger");
        assert_eq!(row1["icon_custom_emoji_id"], "5210952531676504517");
    }

    #[test]
    fn normal_emoji_keyboard_is_visible_and_keeps_actions() {
        let kb = vec![vec![
            pbtn_icon("ADMIN Pp|-1001", Some(BtnStyle::Primary), "PAUSE"),
            pbtn("Close", "close", Some(BtnStyle::Danger), Some("CLOSE")),
            pbtn_url("Help", "https://example.com", None, Some("HELP_SUPPORT")),
        ]];
        let plain = keyboard_to_json_mode(&kb, false);
        assert_eq!(plain["inline_keyboard"][0][0]["text"], "⏸️");
        assert_eq!(plain["inline_keyboard"][0][0]["callback_data"], "ADMIN Pp|-1001");
        assert_eq!(plain["inline_keyboard"][0][1]["text"], "❌ Close");
        assert_eq!(plain["inline_keyboard"][0][1]["style"], "danger");
        assert_eq!(plain["inline_keyboard"][0][2]["url"], "https://example.com");
        assert!(!plain.to_string().contains("icon_custom_emoji_id"));
        // Serialization does not mutate the original premium keyboard.
        assert!(kb[0][0].icon_custom_emoji_id.is_some());
        assert!(keyboard_to_json_mode(&kb, true).to_string().contains("icon_custom_emoji_id"));
    }

    #[test]
    fn all_player_buttons_have_icons_in_rich_and_plain_modes() {
        let texts=crate::utils::rich_panels::PanelTexts::english();
        let mut keyboards=Vec::new();
        for paused in [false,true] {for autoplay in [false,true] {
            keyboards.push(crate::utils::rich_panels::main_rows(-1001,"song","00:00","04:32",0.0,paused,autoplay,&texts));
        }}
        for page in 0..3 {keyboards.push(crate::utils::rich_panels::menu_pages_rows(-1001,"song",page,false,&texts));}
        for keyboard in keyboards {
            let rich=keyboard_to_json_mode(&keyboard,true);
            let plain=keyboard_to_json_mode(&keyboard,false);
            for (i,row) in keyboard.iter().enumerate() {for (j,button) in row.iter().enumerate() {
                assert!(button.style.is_some());assert!(button.icon_custom_emoji_id.is_some());
                assert!(!button.text.trim().is_empty());
                let premium=&rich["inline_keyboard"][i][j];let fallback=&plain["inline_keyboard"][i][j];
                assert!(premium["icon_custom_emoji_id"].as_str().is_some_and(|s|!s.is_empty()&&s.bytes().all(|c|c.is_ascii_digit())));
                assert!(fallback.get("icon_custom_emoji_id").is_none());
                assert!(!fallback["text"].as_str().unwrap().trim().is_empty());
                assert_eq!(premium["callback_data"],fallback["callback_data"]);
                assert_eq!(premium["style"],fallback["style"]);
            }}
        }
    }

    #[test]
    fn player_stop_custom_icon_survives_rich_serialization() {
        let rows=crate::utils::rich_panels::main_rows(-1001,"song","00:00","04:32",0.0,false,false,&crate::utils::rich_panels::PanelTexts::english());
        let premium=keyboard_to_json_mode(&rows,true);
        let stop=&premium["inline_keyboard"][2][1];
        assert_eq!(stop["icon_custom_emoji_id"],"6066654031588107383");
        assert_eq!(stop["style"],"danger");
        assert_eq!(stop["callback_data"],"ADMIN Stop|-1001");
        let plain=keyboard_to_json_mode(&rows,false);
        let stop=&plain["inline_keyboard"][2][1];
        assert!(stop["text"].as_str().unwrap().starts_with("⏹"));
        assert!(stop.get("icon_custom_emoji_id").is_none());
        assert_eq!(stop["callback_data"],"ADMIN Stop|-1001");
        assert_eq!(stop["style"],"danger");
    }

    #[test]
    fn truncate_html_closes_tags_and_keeps_entities() {
        let html = format!("<blockquote><b>{}</b> &amp; more</blockquote>", "x".repeat(2000));
        let out = truncate_html(&html, 1024);
        assert!(out.chars().count() <= 1024, "len {}", out.chars().count());
        assert!(out.ends_with("</b></blockquote>"), "{out}");
        // Entity at the cut boundary is never split.
        let html2 = format!("{}&amp;tail", "y".repeat(1020));
        let out2 = truncate_html(&html2, 1024);
        assert!(out2.chars().count() <= 1024);
        assert!(!out2.contains("&am…") && !out2.contains("&…"), "{out2}");
        // Short input receives quote layout; tg-emoji tags close too.
        assert_eq!(truncate_html("<b>hi</b>", 1024), "<blockquote><b>hi</b></blockquote>");
        let html3 = format!("<tg-emoji emoji-id=\"123\">🎵</tg-emoji>{}", "z".repeat(2000));
        let out3 = truncate_html(&html3, 100);
        assert!(out3.chars().count() <= 100);
        assert!(out3.contains("</tg-emoji>") || !out3.contains("<tg-emoji"), "{out3}");
    }

    #[test]
    fn template_arguments_remain_literal_across_all_command_families() {
        assert_eq!(format_lang("{0} / {1}", &["name {1} {}", "second"]),
            "name {1} {} / second");
        assert_eq!(format_lang("{} {}", &["title {}", "reason {0}"]),
            "title {} reason {0}");
        assert_eq!(format_lang("{1} {} {0} {}", &["A", "B"]), "B A A B");
        assert_eq!(format_lang("{99} {01} {named} {", &["A"]),
            "{99} {01} {named} {");
        assert_eq!(format_lang("🎵 {0} {0}", &["曲名 {1}"]), "🎵 曲名 {1} 曲名 {1}");
        assert_eq!(format_lang("{} {0}", &[]), "{} {0}");
        assert_eq!(format_lang("{999999999999999999999999999999999}", &["A"]),
            "{999999999999999999999999999999999}");
    }

    #[test]
    fn formats_lang_and_rich_markdown() {
        assert_eq!(
            format_lang("Hello {0}, welcome to {1}!", &["Ram", "Aoi"]),
            "Hello Ram, welcome to Aoi!"
        );
        assert_eq!(
            rich_md("**Bold** __Italic__ `code` [Link](https://t.me/aoi)"),
            "<b>Bold</b> <i>Italic</i> <code>code</code> <a href=\"https://t.me/aoi\">Link</a>"
        );
    }
}
