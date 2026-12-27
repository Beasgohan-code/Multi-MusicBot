//! Live Now Playing card, 6-row mobile controls, 3-page menu, and 18s progress ticker.
//!
//! 1:1 port of `AoiMusic/utils/rich_panels.py`.

use crate::core::database::Database;
use crate::core::music::{QueueManager, QueuedTrack, StreamKind};
use crate::utils::i18n::I18n;
use crate::utils::premium_emoji::{escape_html, pe};
use crate::utils::rich_msg::{format_lang, pbtn, BtnStyle, RichKeyboard, TgRichClient};
use crate::utils::thumbnails::build_now_playing_card;
use dashmap::DashMap;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::debug;

#[derive(Debug, Clone)]
pub struct ActivePanel {
    pub chat_id: i64,
    pub message_id: i32,
    pub vidid: String,
    pub menu_page: Option<u8>,
    pub is_photo: bool,
}

#[derive(Clone, Default)]
pub struct PanelManager {
    pub active: Arc<DashMap<i64, ActivePanel>>,
    /// Wired from main (`with_i18n`); without it panels render the
    /// built-in English defaults below.
    i18n: Option<Arc<I18n>>,
    db: Option<Database>,
}

/// Localized panel strings for one chat. `get`/`fmt` look the key up in
/// `strings/langs/<lang>.yml` and fall back to the built-in English
/// default when the key is not translated yet, so panels never show a
/// raw key name.
#[derive(Clone, Default)]
pub struct PanelTexts {
    i18n: Option<Arc<I18n>>,
    lang: String,
}

impl PanelTexts {
    pub fn english() -> Self {
        Self {
            i18n: None,
            lang: "en".to_string(),
        }
    }

    fn get(&self, key: &str, default: &str) -> String {
        match &self.i18n {
            Some(i18n) => {
                let v = i18n.get(&self.lang, key);
                if v == key {
                    default.to_string()
                } else {
                    v
                }
            }
            None => default.to_string(),
        }
    }

    fn fmt(&self, key: &str, default: &str, args: &[&str]) -> String {
        format_lang(&self.get(key, default), args)
    }
}

/// Format seconds into `MM:SS` or `HH:MM:SS`.
pub fn fmt_secs(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Exact 10-slot Xeno progress bar from `AoiMusic/utils/rich_panels.py:_xeno_bar`.
pub fn xeno_bar(pct: f64) -> &'static str {
    // Unavailable/non-finite progress is not evidence that playback completed.
    let pct=if pct.is_finite(){pct.clamp(0.0,100.0)}else{0.0};
    if pct <= 10.0 {
        "◉—————————"
    } else if pct <= 20.0 {
        "—◉————————"
    } else if pct <= 30.0 {
        "——◉———————"
    } else if pct <= 40.0 {
        "———◉——————"
    } else if pct <= 50.0 {
        "————◉—————"
    } else if pct <= 60.0 {
        "—————◉————"
    } else if pct <= 70.0 {
        "——————◉———"
    } else if pct <= 80.0 {
        "———————◉——"
    } else if pct <= 95.0 {
        "————————◉—"
    } else {
        "—————————◉"
    }
}

pub fn source_label(kind: StreamKind, texts: &PanelTexts) -> String {
    match kind {
        StreamKind::Audio => texts.get("panel_source_audio", "ᴀᴜᴅɪᴏ sᴛʀᴇᴀᴍ"),
        StreamKind::Video => texts.get("panel_source_video", "ᴠɪᴅᴇᴏ sᴛʀᴇᴀᴍ"),
        StreamKind::LiveRadio => texts.get("panel_source_live_stream", "ʟɪᴠᴇ sᴛʀᴇᴀᴍ"),
        StreamKind::TelegramAudio => {
            texts.get("panel_source_telegram_audio", "ᴛᴇʟᴇɢʀᴀᴍ ᴀᴜᴅɪᴏ")
        }
        StreamKind::TelegramVideo => {
            texts.get("panel_source_telegram_video", "ᴛᴇʟᴇɢʀᴀᴍ ᴠɪᴅᴇᴏ")
        }
    }
}

/// A second visual card inside the same Telegram caption, not another message/job.
fn next_preview_block(content:String)->String {format!("<blockquote>{content}</blockquote>")}

/// Build the Up Next block matching `rich_panels.py:_next_html`.
pub fn next_html(tracks: &[QueuedTrack], autoplay: bool, texts: &PanelTexts) -> String {
    if tracks.len() <= 1 {
        if autoplay {
            next_preview_block(texts.fmt(
                "panel_up_next_autoplay",
                "{0} <i>ᴜᴘ ɴᴇxᴛ : ᴀᴜᴛᴏᴘʟᴀʏ ᴡɪʟʟ ᴀᴅᴅ ᴀ sɪᴍɪʟᴀʀ sᴏɴɢ</i>",
                &[&pe("SPARKLES_AI")],
            ))
        } else {
            next_preview_block(texts.fmt(
                "panel_up_next_empty",
                "{0} <i>ǫᴜᴇᴜᴇ ᴇᴍᴘᴛʏ · /play</i>",
                &[&pe("QUEUE_LIST")],
            ))
        }
    } else {
        let next = &tracks[1];
        let link = track_title_html(&next.title, next.source_url.as_deref());
        let template = texts.get("panel_up_next", "{0} <b>ᴜᴘ ɴᴇxᴛ :</b> {1}\n⏱ {2}  ·  👤 {3}");
        // Upgrade template icons before interpolation; never rewrite user track/name text.
        let template=template.replace("⏱", &pe("CLOCK_DURATION")).replace("👤", &pe("USER"));
        next_preview_block(format_lang(
            &template,
            &[
                &pe("NEXT_TRACK"),
                &format!("\n<b>{link}</b>"),
                &format!("<code>{}</code>",escape_html(&duration_label(next,texts))),
                &requester_html(next),
            ],
        ))
    }
}

/// Bound visible metadata by Unicode scalar values before escaping Telegram HTML.
fn compact_text(text: &str, limit: usize) -> String {
    let mut chars = text.trim().chars().map(|c|if c.is_control() {' '} else {c});
    let head: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() { format!("{head}…") } else { head }
}

/// Only ordinary web links are rendered; invalid/custom-scheme URLs stay plain text.
fn track_title_html(title: &str, source: Option<&str>) -> String {
    let title = if title.trim().is_empty() {"Untitled track"} else {title};
    let title = escape_html(&compact_text(title, 72));
    match source.filter(|u| u.len() <= 256).and_then(|u| url::Url::parse(u).ok()) {
        Some(u) if matches!(u.scheme(), "https" | "http")
            && u.host_str().is_some() && u.username().is_empty() && u.password().is_none() => {
                format!("<a href=\"{}\">{title}</a>", escape_html(u.as_str()))
            }
        _ => title,
    }
}

/// A missing duration is not the same as a zero-second live broadcast.
fn duration_label(track:&QueuedTrack,texts:&PanelTexts)->String {
    if matches!(track.kind,StreamKind::LiveRadio) {return texts.get("panel_duration_live","LIVE");}
    if !track.duration_label.trim().is_empty() {return compact_text(&track.duration_label,16);}
    if track.duration_secs>0 {fmt_secs(track.duration_secs)}else{texts.get("panel_duration_unknown","Unknown")}
}
fn requester_html(track:&QueuedTrack)->String {
    let name=if track.requested_by.trim().is_empty() {
        if track.requested_by_id==0 {"Autoplay"}else{"Unknown requester"}
    } else {&track.requested_by};
    let name=escape_html(&compact_text(name,32));
    if track.requested_by_id>0 {format!("<a href=\"tg://user?id={}\">{name}</a>",track.requested_by_id)}else{name}
}

/// Fiona-inspired Now Playing caption with a distinct heading and bounded metadata.
pub fn now_playing_body(track:&QueuedTrack,tracks:&[QueuedTrack],autoplay:bool,texts:&PanelTexts)->String {
    now_playing_state_body(track,tracks,autoplay,false,texts)
}

pub fn now_playing_state_body(
    track:&QueuedTrack,tracks:&[QueuedTrack],autoplay:bool,paused:bool,texts:&PanelTexts,
)->String {
    let title_link = track_title_html(&track.title, track.source_url.as_deref());
    let dur = escape_html(&duration_label(track,texts));
    let user = requester_html(track);
    let user = if track.requested_by_id == 0 {format!("{} {user}",pe("SPARKLES_AI"))} else {user};
    let src = source_label(track.kind, texts);
    let up_next = next_html(tracks, autoplay, texts);

    format!(
        "{notes} <b>Chisa</b> · <i>{started}</i>\n\n\
         {title_icon} <b>{title_link}</b>\n\n\
         <blockquote>{duration_icon} <b>{dur_lbl}</b> <code>{dur}</code> · <i>{src}</i>\n\
         {requester_icon} <b>{req_lbl}</b> {user}</blockquote>\n\n\
         {up_next}",
        started = if paused {texts.get("panel_paused", "sᴛʀᴇᴀᴍ ᴘᴀᴜsᴇᴅ")} else {texts.get("panel_started_streaming", "sᴛᴀʀᴛᴇᴅ sᴛʀᴇᴀᴍɪɴɢ")},
        notes = pe(if paused {"PAUSE"} else {"DOUBLE_MUSIC_NOTES"}),
        title_icon = pe("MUSIC_NOTE"),
        duration_icon = pe("CLOCK_DURATION"),
        requester_icon = pe("USER"),
        dur_lbl = texts.get("panel_duration_label", "ᴅᴜʀᴀᴛɪᴏɴ :"),
        req_lbl = texts.get("panel_requested_by_label", "ʀᴇǫᴜᴇsᴛᴇᴅ ʙʏ :"),
    )
}

/// Six-row mobile player: progress, transport, replay/stop, library, discovery, close.
pub fn main_rows(
    chat_id: i64,
    vidid: &str,
    played: &str,
    dur: &str,
    pct: f64,
    paused: bool,
    autoplay: bool,
    texts: &PanelTexts,
) -> RichKeyboard {
    let bar = xeno_bar(pct);
    let pp_style = if paused { BtnStyle::Success } else { BtnStyle::Primary };
    let pp_emoji = if paused { "PLAY" } else { "PAUSE" };

    let auto_label = if autoplay {
        texts.get("panel_btn_auto_on", "ᴀᴜᴛᴏ : ᴏɴ")
    } else {
        texts.get("panel_btn_auto_off", "ᴀᴜᴛᴏ : ᴏғғ")
    };
    let auto_style = Some(if autoplay { BtnStyle::Success } else { BtnStyle::Primary });
    let auto_emoji = if autoplay { "SPARKLES_AI" } else { "BAN_BLOCK" };

    vec![
        // Row 1: live progress bar
        vec![pbtn(
            format!("{played} {bar} {dur}"),
            "GetTimer",
            Some(if paused {BtnStyle::Primary} else {BtnStyle::Success}),
            Some("TIMER"),
        )],
        // Row 2: readable controls retain labels when custom emoji/styles are unavailable.
        vec![
            pbtn(texts.get(if paused {"panel_btn_resume"} else {"panel_btn_pause"}, if paused {"ʀᴇsᴜᴍᴇ"} else {"ᴘᴀᴜsᴇ"}), format!("ADMIN Pp|{chat_id}"), Some(pp_style), Some(pp_emoji)),
            pbtn(texts.get("panel_btn_skip", "sᴋɪᴘ"), format!("ADMIN Skip|{chat_id}"), Some(BtnStyle::Primary), Some("NEXT_TRACK")),
        ],
        // Row 3: restart and destructive action, with room for translated labels.
        vec![
            pbtn(texts.get("panel_btn_replay", "ʀᴇᴘʟᴀʏ"), format!("ADMIN Replay|{chat_id}"), Some(BtnStyle::Primary), Some("REPEAT")),
            pbtn(texts.get("panel_btn_stop", "sᴛᴏᴘ"), format!("ADMIN Stop|{chat_id}"), Some(BtnStyle::Danger), Some("STOP")),
        ],
        // Row 4: Playlist + Autoplay toggle
        vec![
            pbtn(
                texts.get("panel_btn_playlist", "ᴘʟᴀʏʟɪsᴛ"),
                format!("add_playlist {vidid}"),
                Some(BtnStyle::Success),
                Some("PLUS"),
            ),
            pbtn(
                auto_label,
                format!("AutoplayToggle|{chat_id}"),
                auto_style,
                Some(auto_emoji),
            ),
        ],
        // Row 5: primary controls menu before discovery, following Fiona's hierarchy.
        vec![
            pbtn(
                texts.get("panel_btn_menu", "ᴍᴇɴᴜ"),
                format!("PanelMarkup {vidid}|{chat_id}"),
                Some(BtnStyle::Primary),
                Some("SLIDERS_EQ"),
            ),
            pbtn(
                texts.get("panel_btn_suggest", "sᴜɢɢᴇsᴛ"),
                format!("GetSuggestions|{chat_id}"),
                Some(BtnStyle::Primary),
                Some("SPARKLES_AI"),
            ),
        ],
        // Row 6: inspect the upcoming queue without opening a controls submenu.
        vec![
            pbtn(texts.get("panel_btn_queue", "ǫᴜᴇᴜᴇ"),format!("GetQueued g|{vidid}"),Some(BtnStyle::Primary),Some("QUEUE_LIST")),
            pbtn(texts.get("CLOSE_BUTTON", "ᴄʟᴏsᴇ"), "close", Some(BtnStyle::Danger), Some("CLOSE")),
        ],
    ]
}

/// Build the 3-page Controls Menu keyboard matching `rich_panels.py:menu_pages_rows`.
pub fn menu_pages_rows(
    chat_id: i64,
    vidid: &str,
    page: u8,
    paused: bool,
    texts: &PanelTexts,
) -> RichKeyboard {
    let p = page % 3;
    match p {
        0 => vec![
            vec![
                pbtn(
                    if paused {
                        texts.get("panel_btn_resume", "ʀᴇsᴜᴍᴇ")
                    } else {
                        texts.get("panel_btn_pause", "ᴘᴀᴜsᴇ")
                    },
                    format!("ADMIN Pp|{chat_id}"),
                    Some(if paused { BtnStyle::Success } else { BtnStyle::Primary }),
                    Some(if paused { "PLAY" } else { "PAUSE" }),
                ),
                pbtn(
                    texts.get("panel_btn_skip", "sᴋɪᴘ"),
                    format!("ADMIN Skip|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("NEXT_TRACK"),
                ),
                pbtn(
                    texts.get("panel_btn_stop", "sᴛᴏᴘ"),
                    format!("ADMIN Stop|{chat_id}"),
                    Some(BtnStyle::Danger),
                    Some("STOP"),
                ),
            ],
            vec![
                pbtn(
                    texts.get("panel_btn_queue", "ǫᴜᴇᴜᴇ"),
                    format!("GetQueued g|{vidid}"),
                    Some(BtnStyle::Primary),
                    Some("QUEUE_LIST"),
                ),
                pbtn(
                    texts.get("panel_btn_loop", "ʟᴏᴏᴘ"),
                    format!("ADMIN Loop|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("REPEAT"),
                ),
            ],
            vec![
                pbtn(
                    texts.get("panel_btn_prev", "ᴘʀᴇᴠ"),
                    format!("Pages Back|0|{vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("BACK_ARROW"),
                ),
                pbtn(
                    texts.get("BACK_BUTTON", "ʙᴀᴄᴋ"),
                    format!("MainMarkup {vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("HOME"),
                ),
                pbtn(
                    texts.get("panel_btn_next", "ɴᴇxᴛ"),
                    format!("Pages Forw|0|{vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("FORWARD_ARROW"),
                ),
            ],
        ],
        1 => vec![
            vec![
                pbtn(
                    texts.get("panel_btn_mute", "ᴍᴜᴛᴇ"),
                    format!("ADMIN Mute|{chat_id}"),
                    Some(BtnStyle::Danger),
                    Some("VOLUME_MUTE"),
                ),
                pbtn(
                    texts.get("panel_btn_unmute", "ᴜɴᴍᴜᴛᴇ"),
                    format!("ADMIN Unmute|{chat_id}"),
                    Some(BtnStyle::Success),
                    Some("VOLUME_UP"),
                ),
            ],
            vec![
                pbtn(
                    texts.get("panel_btn_shuffle", "sʜᴜғғʟᴇ"),
                    format!("ADMIN Shuffle|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("SHUFFLE"),
                ),
                pbtn(
                    texts.get("panel_btn_vote_skip", "ᴠᴏᴛᴇ-sᴋɪᴘ"),
                    format!("VSkip|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("USERS_GROUP"),
                ),
            ],
            vec![
                pbtn(
                    texts.get("panel_btn_prev", "ᴘʀᴇᴠ"),
                    format!("Pages Back|1|{vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("BACK_ARROW"),
                ),
                pbtn(
                    texts.get("BACK_BUTTON", "ʙᴀᴄᴋ"),
                    format!("MainMarkup {vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("HOME"),
                ),
                pbtn(
                    texts.get("panel_btn_next", "ɴᴇxᴛ"),
                    format!("Pages Forw|1|{vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("FORWARD_ARROW"),
                ),
            ],
        ],
        _ => vec![
            vec![
                pbtn(
                    "-10s",
                    format!("ADMIN 1|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("PREVIOUS_TRACK"),
                ),
                pbtn(
                    "+10s",
                    format!("ADMIN 2|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("NEXT_TRACK"),
                ),
            ],
            vec![
                pbtn(
                    "-30s",
                    format!("ADMIN 3|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("BACK_ARROW"),
                ),
                pbtn(
                    "+30s",
                    format!("ADMIN 4|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("FORWARD_ARROW"),
                ),
            ],
            vec![
                pbtn(
                    texts.get("panel_btn_prev", "ᴘʀᴇᴠ"),
                    format!("Pages Back|2|{vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("BACK_ARROW"),
                ),
                pbtn(
                    texts.get("BACK_BUTTON", "ʙᴀᴄᴋ"),
                    format!("MainMarkup {vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("HOME"),
                ),
                pbtn(
                    texts.get("panel_btn_next", "ɴᴇxᴛ"),
                    format!("Pages Forw|2|{vidid}|{chat_id}"),
                    Some(BtnStyle::Primary),
                    Some("FORWARD_ARROW"),
                ),
            ],
        ],
    }
}

impl PanelManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Wire localization (main): panel texts then follow each chat's
    /// `db.get_lang(chat_id)` language instead of English defaults.
    pub fn with_i18n(mut self, i18n: Arc<I18n>, db: Database) -> Self {
        self.i18n = Some(i18n);
        self.db = Some(db);
        self
    }

    async fn texts_for(&self, chat_id: i64) -> PanelTexts {
        let lang = match &self.db {
            Some(db) => db.get_lang(chat_id).await,
            None => "en".to_string(),
        };
        PanelTexts {
            i18n: self.i18n.clone(),
            lang,
        }
    }

    /// Shared image/text delivery; neither renderer nor upload changes panel ownership.
    async fn send_track_card(
        &self,
        tg: &TgRichClient,
        chat_id: i64,
        track: &QueuedTrack,
        caption: &str,
        kb: &RichKeyboard,
        played: &str,
    ) -> anyhow::Result<(i32, bool)> {
        let card_path = build_now_playing_card(
            &track.title,
            "Chisa",
            &track.duration_label,
            &track.requested_by,
            played,
            track.thumbnail.as_deref(),
        )
        .await
        .ok();

        let (msg_id, is_photo) = if let Some(path) = card_path {
            match tg
                .send_photo_file(chat_id, &path, caption, Some(kb), None)
                .await
            {
                Ok(id) => (id, true),
                Err(_) => {
                    let id = tg
                        .send_message(chat_id, caption, Some(kb), None, true)
                        .await?;
                    (id, false)
                }
            }
        } else {
            let id = tg
                .send_message(chat_id, caption, Some(kb), None, true)
                .await?;
            (id, false)
        };

        Ok((msg_id, is_photo))
    }

    /// A static mirror: never delete, register, or replace the ticking live panel.
    pub async fn send_snapshot(
        &self,
        tg: &TgRichClient,
        queue: &QueueManager,
        destination: i64,
        source_chat: i64,
        autoplay: bool,
    ) -> anyhow::Result<i32> {
        let tracks = queue.list(source_chat);
        let track = tracks.first().ok_or_else(|| anyhow::anyhow!("queue changed before snapshot"))?;
        let texts = self.texts_for(destination).await;
        let caption = format!("<b>{}</b>\n\n{}",
            texts.get("panel_snapshot_label", "📸 Player snapshot · not live"),
            now_playing_state_body(track, &tracks, autoplay, queue.is_paused(source_chat), &texts));
        let played = fmt_secs(track.position_secs);
        // Mirrors deliberately have no transport controls: the live panel remains
        // the sole control surface and callbacks cannot cross channel/chat context.
        let kb = Vec::new();
        let (message_id, _) = self.send_track_card(tg, destination, track, &caption, &kb, &played).await?;
        Ok(message_id)
    }

    /// Generate thumbnail, send Now Playing photo card, replace any old panel, and track it.
    pub async fn spawn_now_playing(
        &self,
        tg: &TgRichClient,
        queue: &QueueManager,
        chat_id: i64,
        track: &QueuedTrack,
        autoplay: bool,
    ) -> anyhow::Result<i32> {
        // Delete previous Now Playing panel for this chat if present
        if let Some((_, old)) = self.active.remove(&chat_id) {
            let _ = tg.delete_message(chat_id, old.message_id).await;
        }

        let texts = self.texts_for(chat_id).await;
        let tracks = queue.list(chat_id);
        let caption = now_playing_state_body(track, &tracks, autoplay, queue.is_paused(chat_id), &texts);
        let played = fmt_secs(track.position_secs);
        let pct = if track.duration_secs > 0 {
            (track.position_secs as f64 / track.duration_secs as f64) * 100.0
        } else {
            0.0
        };
        let kb = main_rows(
            chat_id,
            &track.id,
            &played,
            &duration_label(track,&texts),
            pct,
            queue.is_paused(chat_id),
            autoplay,
            &texts,
        );

        let (msg_id, is_photo) = self.send_track_card(tg, chat_id, track, &caption, &kb, &played).await?;

        self.active.insert(
            chat_id,
            ActivePanel {
                chat_id,
                message_id: msg_id,
                vidid: track.id.clone(),
                menu_page: None,
                is_photo,
            },
        );
        Ok(msg_id)
    }

    /// Refresh the active panel's caption & keyboard (respecting whether main or menu view is open).
    pub async fn refresh_panel(
        &self,
        tg: &TgRichClient,
        queue: &QueueManager,
        chat_id: i64,
        autoplay: bool,
    ) {
        let Some(panel) = self.active.get(&chat_id).map(|p| p.clone()) else {
            return;
        };
        let Some(track) = queue.current(chat_id) else {
            return;
        };
        let texts = self.texts_for(chat_id).await;
        let tracks = queue.list(chat_id);
        let paused = queue.is_paused(chat_id);
        let kb = match panel.menu_page {
            Some(page) => menu_pages_rows(chat_id, &track.id, page, paused, &texts),
            None => {
                let played = fmt_secs(track.position_secs);
                let pct = if track.duration_secs > 0 {
                    (track.position_secs as f64 / track.duration_secs as f64) * 100.0
                } else {
                    0.0
                };
                main_rows(
                    chat_id,
                    &track.id,
                    &played,
                    &duration_label(&track,&texts),
                    pct,
                    paused,
                    autoplay,
                    &texts,
                )
            }
        };
        let caption = now_playing_state_body(&track, &tracks, autoplay, paused, &texts);
        let _ = tg
            .edit_message(
                chat_id,
                panel.message_id,
                &caption,
                Some(&kb),
                Some(panel.is_photo),
            )
            .await;
    }

    /// Switch the Now Playing panel to a specific 3-page controls menu page.
    pub async fn show_menu(
        &self,
        tg: &TgRichClient,
        queue: &QueueManager,
        chat_id: i64,
        message_id: i32,
        vidid: &str,
        page: u8,
    ) {
        let p = page % 3;
        if let Some(mut entry) = self.active.get_mut(&chat_id) {
            entry.menu_page = Some(p);
        }
        let paused = queue.is_paused(chat_id);
        let texts = self.texts_for(chat_id).await;
        let kb = menu_pages_rows(chat_id, vidid, p, paused, &texts);
        let _ = tg.edit_reply_markup(chat_id, message_id, &kb).await;
    }

    /// Return the Now Playing panel from the 3-page controls menu back to the 5-row main buttons.
    pub async fn show_main(
        &self,
        tg: &TgRichClient,
        queue: &QueueManager,
        chat_id: i64,
        message_id: i32,
        vidid: &str,
        autoplay: bool,
    ) {
        if let Some(mut entry) = self.active.get_mut(&chat_id) {
            entry.menu_page = None;
        }
        let paused = queue.is_paused(chat_id);
        let texts = self.texts_for(chat_id).await;
        let (played, dur, pct) = if let Some(track) = queue.current(chat_id) {
            let pct = if track.duration_secs > 0 {
                (track.position_secs as f64 / track.duration_secs as f64) * 100.0
            } else {
                0.0
            };
            (fmt_secs(track.position_secs), duration_label(&track,&texts), pct)
        } else {
            ("00:00".to_string(), "00:00".to_string(), 0.0)
        };
        let kb = main_rows(chat_id, vidid, &played, &dur, pct, paused, autoplay, &texts);
        let _ = tg.edit_reply_markup(chat_id, message_id, &kb).await;
    }

    /// Spawn background 18s live ticker that advances active tracks and refreshes progress bars.
    pub fn spawn_live_ticker(
        self,
        tg: TgRichClient,
        queue: QueueManager,
        autoplay_fn: Arc<dyn Fn(i64) -> bool + Send + Sync>,
    ) {
        tokio::spawn(async move {
            let mut tick = interval(Duration::from_secs(18));
            tick.tick().await; // skip immediate first tick
            loop {
                tick.tick().await;
                let panels: Vec<ActivePanel> =
                    self.active.iter().map(|e| e.value().clone()).collect();
                for panel in panels {
                    if panel.menu_page.is_some() {
                        continue;
                    }
                    if queue.is_paused(panel.chat_id) {
                        continue;
                    }
                    let Some(track) = queue.tick_position(panel.chat_id, 18) else {
                        self.active.remove(&panel.chat_id);
                        continue;
                    };
                    let played = fmt_secs(track.position_secs);
                    let pct = if track.duration_secs > 0 {
                        (track.position_secs as f64 / track.duration_secs as f64) * 100.0
                    } else {
                        0.0
                    };
                    let texts = self.texts_for(panel.chat_id).await;
                    let kb = main_rows(
                        panel.chat_id,
                        &track.id,
                        &played,
                        &duration_label(&track,&texts),
                        pct,
                        false,
                        autoplay_fn(panel.chat_id),
                        &texts,
                    );
                    if let Err(e) = tg.edit_reply_markup(panel.chat_id, panel.message_id, &kb).await {
                        debug!("live ticker edit skipped for {}: {e}", panel.chat_id);
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_metadata_live_duration_and_paused_status_are_explicit() {
        let texts=PanelTexts::english();
        let mut track=QueuedTrack {
            id:"song".into(),title:"  ".into(),duration_secs:125,duration_label:"".into(),
            stream_url:String::new(),source_url:None,thumbnail:None,kind:StreamKind::Audio,
            requested_by:"".into(),requested_by_id:42,position_secs:0,
        };
        let body=now_playing_state_body(&track,&[],false,true,&texts);
        for text in ["sᴛʀᴇᴀᴍ ᴘᴀᴜsᴇᴅ","Untitled track","02:05","Unknown requester","tg://user?id=42"] {
            assert!(body.contains(text),"{text}");
        }
        assert!(!body.contains("sᴛᴀʀᴛᴇᴅ sᴛʀᴇᴀᴍɪɴɢ"));
        assert!(!source_label(StreamKind::Audio,&texts).contains("ʏᴏᴜᴛᴜʙᴇ"));
        track.duration_secs=0;
        assert_eq!(duration_label(&track,&texts),"Unknown");
        track.kind=StreamKind::LiveRadio;track.duration_label="00:00".into();
        assert_eq!(duration_label(&track,&texts),"LIVE");
        track.requested_by_id=0;
        assert_eq!(requester_html(&track),"Autoplay");
        track.requested_by="<Admin>\nInjected".into();
        assert_eq!(requester_html(&track),"&lt;Admin&gt; Injected");
        assert_eq!(compact_text(" first\nsecond\tthird ",80),"first second third");
        assert!(now_playing_body(&track,&[],true,&texts).contains("sᴛᴀʀᴛᴇᴅ sᴛʀᴇᴀᴍɪɴɢ"));
    }

    #[test]
    fn next_preview_has_separate_title_and_premium_metadata() {
        let track=QueuedTrack {
            id:"test".into(),title:"Next <unsafe>".into(),duration_secs:120,duration_label:"02:00".into(),
            stream_url:String::new(),source_url:None,thumbnail:None,kind:StreamKind::Audio,
            requested_by:"Listener <unsafe>".into(),requested_by_id:42,position_secs:0,
        };
        let tracks=vec![track.clone(),track];
        let preview=next_html(&tracks,false,&PanelTexts::english());
        assert!(preview.starts_with("<blockquote>"));assert!(preview.ends_with("</blockquote>"));
        assert!(preview.contains("\n<b>Next &lt;unsafe&gt;</b>"));
        assert!(preview.contains("<code>02:00</code>"));
        for key in ["NEXT_TRACK","CLOCK_DURATION","USER"] {assert!(preview.contains(&pe(key)));}
        assert!(!preview.contains("<unsafe>"));
        for autoplay in [false,true] {
            let empty=next_html(&[],autoplay,&PanelTexts::english());
            assert!(empty.starts_with("<blockquote>"));assert!(empty.ends_with("</blockquote>"));
            assert!(!empty.contains("<unsafe>"));
        }
    }

    #[test]
    fn premium_metadata_keeps_user_text_literal() {
        let track=QueuedTrack {
            id:"test".into(),title:"Song <unsafe> ⏱".into(),duration_secs:120,duration_label:"02:00".into(),
            stream_url:String::new(),source_url:None,thumbnail:None,kind:StreamKind::Audio,
            requested_by:"Listener 👤 <unsafe>".into(),requested_by_id:42,position_secs:0,
        };
        let body=now_playing_body(&track,&[],false,&PanelTexts::english());
        for key in ["MUSIC_NOTE","CLOCK_DURATION","USER"] {assert!(body.contains(&pe(key)));}
        assert!(body.contains("Song &lt;unsafe&gt; ⏱"));
        assert!(body.contains("Listener 👤 &lt;unsafe&gt;"));
        assert!(!body.contains("<unsafe>"));
        assert!(body.contains("ǫᴜᴇᴜᴇ ᴇᴍᴘᴛʏ · /play"));
        let tracks=vec![track.clone(),track];
        let next=next_html(&tracks,false,&PanelTexts::english());
        assert!(next.contains(&pe("CLOCK_DURATION")));assert!(next.contains(&pe("USER")));
        assert!(next.contains("Listener 👤 &lt;unsafe&gt;"));
    }

    #[test]
    fn streaming_card_keeps_longer_title_and_escapes_requester() {
        let track = QueuedTrack {
            id: "song".into(), title: "Amsham ft. M.H.R, Bhumi,Circle Tone | ( no music video)".into(),
            duration_secs: 272, duration_label: "04:32".into(), stream_url: String::new(),
            source_url: None, thumbnail: None, kind: StreamKind::Audio,
            requested_by: "Autoplay <unsafe>".into(), requested_by_id: 0, position_secs: 0,
        };
        let body = now_playing_body(&track, &[], true, &PanelTexts::english());
        assert!(body.contains(&track.title));
        assert!(body.contains("<b>Chisa</b> · <i>"));
        assert!(body.contains(&format!("<b>{}</b>",track.title)));
        assert!(body.contains("<code>04:32</code> · <i>"));
        assert!(body.contains(&pe("CLOCK_DURATION")));
        assert!(body.contains(&pe("USER")));
        assert!(!body.contains("\n\n▸"));
        assert!(body.contains("Autoplay &lt;unsafe&gt;"));
        assert!(!body.contains("<unsafe>"));
        assert!(body.find("sᴛᴀʀᴛᴇᴅ sᴛʀᴇᴀᴍɪɴɢ").unwrap() < body.find("<blockquote>").unwrap());
    }

    #[test]
    fn main_player_colors_are_explicit_in_every_state() {
        for paused in [false,true] {
            for autoplay in [false,true] {
                let rows = main_rows(-1001,"vid123","00:00","04:32",0.0,paused,autoplay,&PanelTexts::english());
                assert!(rows.iter().flatten().all(|button|button.style.is_some()));
                assert_eq!(rows[1][0].style,Some(if paused {BtnStyle::Success} else {BtnStyle::Primary}));
                assert_eq!(rows[2][1].style,Some(BtnStyle::Danger));
                assert_eq!(rows[3][1].style,Some(if autoplay {BtnStyle::Success} else {BtnStyle::Primary}));
                assert_eq!(rows[3][1].callback_data.as_deref(),Some("AutoplayToggle|-1001"));
                assert_eq!(rows[5][1].style,Some(BtnStyle::Danger));
            }
        }
    }

    #[test]
    fn mobile_player_layout_keeps_stop_id_and_actions() {
        for paused in [false,true] {for autoplay in [false,true] {
            let rows=main_rows(-1001,"song","00:00","04:32",0.0,paused,autoplay,&PanelTexts::english());
            assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(),vec![1,2,2,2,2,2]);
            let stop=&rows[2][1];
            assert_eq!(stop.callback_data.as_deref(),Some("ADMIN Stop|-1001"));
            assert_eq!(stop.icon_custom_emoji_id.as_deref(),Some("6066654031588107383"));
            assert_eq!(stop.style,Some(BtnStyle::Danger));
            assert!(!stop.text.trim().is_empty());
            let callbacks=rows.iter().flatten().filter_map(|b|b.callback_data.as_deref()).collect::<std::collections::HashSet<_>>();
            assert_eq!(callbacks.len(),11);
            for cb in ["GetTimer","ADMIN Pp|-1001","ADMIN Skip|-1001","ADMIN Replay|-1001","add_playlist song","AutoplayToggle|-1001","PanelMarkup song|-1001","GetSuggestions|-1001","GetQueued g|song","close"] {assert!(callbacks.contains(cb),"{cb}");}
        }}
    }

    #[test]
    fn invalid_progress_never_looks_complete() {
        for pct in [f64::NAN,f64::INFINITY,f64::NEG_INFINITY,-10.0] {assert_eq!(xeno_bar(pct),xeno_bar(0.0));}
        assert_eq!(xeno_bar(120.0),xeno_bar(100.0));
        let paused=main_rows(-1001,"song","00:10","04:32",10.0,true,false,&PanelTexts::english());
        assert_eq!(paused[0][0].style,Some(BtnStyle::Primary));
    }

    #[test]
    fn mobile_controls_cover_every_loaded_locale() {
        let i18n=Arc::new(I18n::load("strings").unwrap());
        for lang in i18n.available_languages() {
            let texts=PanelTexts{i18n:Some(Arc::clone(&i18n)),lang};
            for paused in [false,true] {for autoplay in [false,true] {
                let rows=main_rows(-1001,"song","00:10","04:32",10.0,paused,autoplay,&texts);
                assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(),vec![1,2,2,2,2,2]);
                assert!(rows.iter().flatten().all(|b|!b.text.trim().is_empty()&&b.style.is_some()));
                assert_eq!(rows[2][1].icon_custom_emoji_id.as_deref(),Some("6066654031588107383"));
                assert_eq!(rows[2][1].callback_data.as_deref(),Some("ADMIN Stop|-1001"));
            }}
        }
    }

    #[tokio::test]
    async fn empty_snapshot_does_not_touch_the_live_panel() {
        let manager = PanelManager::default();
        manager.active.insert(-1001, ActivePanel {
            chat_id: -1001, message_id: 77, vidid: "existing".to_string(),
            menu_page: None, is_photo: true,
        });
        let queue = QueueManager::new();
        let client = TgRichClient::new("unused-no-network".to_string());
        assert!(manager.send_snapshot(&client, &queue, -1002, -1001, false).await.is_err());
        assert_eq!(manager.active.len(), 1);
        assert_eq!(manager.active.get(&-1001).unwrap().message_id, 77);
    }

    #[test]
    fn builds_exact_6_row_main_panel_and_3_page_menu() {
        let texts = PanelTexts::english();
        let rows = main_rows(-1001, "vid123", "01:10", "04:28", 26.0, false, true, &texts);
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0][0].text, "01:10 ——◉——————— 04:28");
        assert_eq!(rows[0][0].callback_data.as_deref(), Some("GetTimer"));
        assert_eq!(rows[1].len(), 2);
        assert_eq!(rows[1][0].text, "ᴘᴀᴜsᴇ");
        assert_eq!(rows[1][1].text, "sᴋɪᴘ");
        assert_eq!(rows[2][0].text, "ʀᴇᴘʟᴀʏ");
        assert_eq!(rows[2][1].text, "sᴛᴏᴘ");
        assert_eq!(rows[1][0].callback_data.as_deref(), Some("ADMIN Pp|-1001"));
        assert_eq!(rows[3][0].text, "ᴘʟᴀʏʟɪsᴛ");
        assert_eq!(rows[3][1].text, "ᴀᴜᴛᴏ : ᴏɴ");
        assert_eq!(rows[4][0].text, "ᴍᴇɴᴜ");
        assert_eq!(rows[4][1].text, "sᴜɢɢᴇsᴛ");
        assert_eq!(rows[5][1].text, "ᴄʟᴏsᴇ");

        let p0 = menu_pages_rows(-1001, "vid123", 0, false, &texts);
        assert_eq!(p0.len(), 3);
        assert_eq!(p0[0][0].text, "ᴘᴀᴜsᴇ");
        assert_eq!(p0[1][0].callback_data.as_deref(), Some("GetQueued g|vid123"));
        let p1 = menu_pages_rows(-1001, "vid123", 1, false, &texts);
        assert_eq!(p1[1][1].callback_data.as_deref(), Some("VSkip|-1001"));
        let p2 = menu_pages_rows(-1001, "vid123", 2, false, &texts);
        assert_eq!(p2[0][0].text, "-10s");
        assert_eq!(p2[1][1].text, "+30s");
    }

    #[test]
    fn bounded_titles_escape_markup_and_reject_non_web_links() {
        assert_eq!(track_title_html("<Song & Artist>", Some("javascript:alert(1)")), "&lt;Song &amp; Artist&gt;");
        assert_eq!(track_title_html("Track", Some("https://user:pass@example.com")), "Track");
        assert_eq!(track_title_html("Track", Some("not a url")), "Track");
        assert!(track_title_html("Song", Some("https://example.com/?a=1&b=2")).contains("a=1&amp;b=2"));
        let title = "🎵".repeat(100);
        assert_eq!(compact_text(&title, 48).chars().count(), 49);
        assert_eq!(compact_text("short", 48), "short");
    }

    #[test]
    fn transport_buttons_preserve_actions_and_paused_state() {
        let texts = PanelTexts::english();
        let rows = main_rows(-1001, "vid123", "00:00", "LIVE", 0.0, true, false, &texts);
        assert_eq!(rows[1][0].style, Some(BtnStyle::Success));
        assert_eq!(rows[1][0].text, "ʀᴇsᴜᴍᴇ");
        assert_eq!(rows[1][1].callback_data.as_deref(), Some("ADMIN Skip|-1001"));
        assert_eq!(rows[2][0].callback_data.as_deref(), Some("ADMIN Replay|-1001"));
        assert_eq!(rows[2][1].callback_data.as_deref(), Some("ADMIN Stop|-1001"));
        assert_eq!(rows[5][1].style, Some(BtnStyle::Danger));
    }

    #[test]
    fn next_html_respects_autoplay_state() {
        // Autoplay ON + empty queue must not say "turn on autoplay".
        let texts = PanelTexts::english();
        let on = next_html(&[], true, &texts);
        assert!(on.contains("ᴀᴜᴛᴏᴘʟᴀʏ ᴡɪʟʟ ᴀᴅᴅ"), "{on}");
        let off = next_html(&[], false, &texts);
        assert!(off.contains("ᴛᴜʀɴ ᴏɴ ᴀᴜᴛᴏᴘʟᴀʏ"), "{off}");
    }
}
