# Chisa (Rust)

Rust Telegram music bot based on the upstream project recorded in [UPSTREAM.json](UPSTREAM.json) — Telegram Voice Chat Music, Video Streaming & Group Management Bot. Zero Python runtime required in production.

## Local upgrades and verification

See [source comparison and upgrade limits](COMPARISON.md),
[Render setup](REPLACEMENT.md), and [upstream provenance](UPSTREAM.json).
This is a source-based personal test deployment, not certified live playback.
An offline preflight aggregates setup problems without printing secret values:

```bash
# Set runtime environment variables privately first. Does not read .env itself.
python3 scripts/doctor.py
python3 -m unittest discover -s scripts -p 'test_*.py' -v
```

Python is optional operator tooling only, not required in the Rust container.
A successful preflight is **not** a Mongo/Telegram/native-voice readiness check.

## Quick Start

```bash
cp .env.example .env
# Fill in required values privately, including OWNER_ID and LOGGER_ID.
# See .env.example and REPLACEMENT.md; never commit the resulting .env.

# Run offline test suite
cargo test --locked

# Build & run (voice chat is a default feature)
cargo build --locked --release --features voice-native
./target/release/aoitgmusicbot
```

### Enable Native MTProto Userbot & Telegram Voice Chat (`tgcalls` / `ferogram`)

```bash
cargo build --locked --release --features mtproto,voice-native
```

### Run Live Integration Tests (Requires `.env` Credentials)

```bash
cargo test -- --ignored
```

## Docker / Heroku Deployment

```bash
docker build -t aoitgmusicbot-rust .
docker run --env-file .env -p 8080:8080 aoitgmusicbot-rust
```

- `Dockerfile`: Multi-stage `rust:1-bookworm` builder -> minimal `debian:bookworm-slim` + `ffmpeg` runtime (zero Python).
- `Procfile` & `heroku.yml`: inherited upstream deployment files, not verified here.
- `GET /health`: process summary, not dependency/playback readiness.
- `GET /metrics`: disabled unless METRICS_TOKEN is set; requires x-metrics-token header.
- Docker uses port 8080 unless PORT is overridden; match the published container port.

## Architecture Overview

- `src/config/` — All 52 environment variables with secret-redacted `Debug`.
- `src/core/database/` — Official `mongodb` driver matching `queen` DB and all 43 collections + `moka`/`DashMap` hot cache.
- `src/core/media_api/` — Aoi Music API (`https://www.aoinetwork.in`) client with auth, signed `/stream/` permalinks, and fallback.
- `src/core/music/` — Multi-group queue, loop, shuffle, seek, autoplay, and voteskip engine.
- `src/core/userbot/` — Pure-Rust Pyrogram v2 `STRING_SESSIONS` binary decoder + multi-assistant failover manager.
- `src/core/voice/` — Real FFmpeg PCM/video streaming pipeline + `tgcalls` feature-gated WebRTC transport.
- `src/core/bot/` — Teloxide dispatcher, multi-prefix command parser, callback & inline query router.
- `src/platforms/` — YouTube, Spotify, Apple Music, SoundCloud, JioSaavn, Resso, Telegram, Carbon, and Live Radio.
- `src/plugins/` — `play`, `admins`, `manage` (full group management), `sudo` (owner/sudo tools), and `tools`.
- `src/utils/` — All 150 Musiciconis premium emoji IDs, 7-language YAML i18n (`strings/`), pure-Rust thumbnail compositor (`assets/`), system stats, and permissions.
- `src/web/` — Axum `/`, `/health`, and `/metrics` server.


## Status cards and optional health probe

The startup logger attempts Telegram's native `sendRichMessage` with a real
heading/table populated from bot identity and runtime state. An explicit API
400/404 rejection falls back to an expandable HTML key/value card; transport
uncertainty is not retried. The public Start screen uses the selected MP4,
adds a localized heading and expandable feature details. Playback is marked
**Not checked**, never inferred from successful authentication alone.

The Rust service already runs its HTTP server on `0.0.0.0:$PORT` with `/health`.
Do not start another Flask/Python server on that port. From a machine with Python:

```bash
# Local running Rust service (defaults to port 8080, or respects PORT)
python3 keep_alive.py
# Public deployment, if you own/operate this endpoint:
HEALTH_URL=https://multi-musicbot.onrender.com/health python3 keep_alive.py
```

By default the optional standard-library script checks once and exits 0 for a
recognized Rust process response, 1 otherwise. It also provides a Fiona-style
health server API and optional continuous monitor (see below). Neither mode
verifies playback or prevents free hosting suspension. It is not installed/run
in the Rust Docker image. No tokens or database credentials are needed.


## Offline messages and classic ping

On every startup the bot intentionally clears Telegram's pending update queue
before polling. Commands sent while it was offline will not replay, but pending
join/moderation/callback events are discarded too. If clearing fails, polling
stops rather than consuming the backlog. This does not clear every live-process
network reconnect; run one bot instance only.

`/ping` again uses the classic image/resource card. Its timing includes image
message delivery, not just network latency; callback latency is not measured.
Host-visible resource percentages are estimates, not this bot's allocation.


## Shutdown notifications

With LOGGER_ID configured and `/logger enable` saved, a normal dispatcher stop
attempts a `#BotStopped` card before exit. It shows the real bot identity, process
start time, uptime and shutdown timestamp in IST. On Unix the polling dispatcher
also listens for SIGTERM (used by container hosts), alongside Ctrl+C handling.
Native rich delivery has the same confirmed-rejection HTML fallback as startup.
A hard kill, crash, network outage, or host grace-period expiry can prevent this
best-effort message. No clone cleanup or voice teardown success is inferred.


### Health during shutdown

`/health` reports process lifecycle (`running` or `stopping`), not playback
readiness. It returns HTTP503/ok=false when the shutdown token is cancelled;
during listener draining you may instead see connection failure. Health/metrics
responses use no-store headers. Metrics scans run on a blocking worker after
authentication; system percentages remain host-visible estimates.


## Fiona-style optional Python keep-alive module

The existing Rust HTTP server remains the production health service on `$PORT`.
For an operator integration with Python 3.10+, `keep_alive.py` now also exposes
`start_server`, `beat`, `set_ready`, and `stop_server` like Fiona's health module:

```python
from keep_alive import start_server, beat, set_ready, stop_server

server = start_server(host="127.0.0.1", port=8081)
# After YOUR integration has actually verified these components:
beat({"telegram": True})
set_ready(True)
# Keep refreshing beat() from the real runtime; stale heartbeats fail readiness.
# When shutting down:
set_ready(False)
stop_server(server)
```

The imported server starts **not ready**. `/live` and `/ping` check its liveness;
`/health`, `/ready` and `/` require explicit readiness, a fresh heartbeat and no
false component. Health of this Python process alone is not Rust bot readiness.
Do not pass secrets or private values as component labels; snapshots are public.

To run it as an **optional separate monitor** of the Rust process:

```bash
KEEP_ALIVE_PORT=8081 HEALTH_URL=http://127.0.0.1:8080/health python3 keep_alive.py --serve
```

Monitor mode polls Rust every 30 seconds and sets sidecar readiness from the
result. `KEEP_ALIVE_PORT` defaults to **8081**, not the Rust `$PORT`; choose an
unused port. It does not replace Render's existing health check or require a
second server in the production container. Two local processes are only needed
if you explicitly choose this optional operator setup. SIGTERM/Ctrl+C stop the
monitor cleanly. Neither self-pinging nor an external monitor guarantees a free
host will stay awake; follow hosting policies.


### Integrated Fiona-style self-ping (Rust deployment)

The running Rust process now starts its own bounded liveness ping task; Python is
not required. Like Fiona, `RENDER_EXTERNAL_URL` enables the public ping by default.
Alternatively set `KEEP_ALIVE_PING_URL` to this service's public HTTP(S) base URL.
The target appends `/live` unless it already ends in `/live` or `/ping`.
`KEEP_ALIVE_SELF_PING=false` disables it. With no URL, no self-ping runs.

It waits 25 seconds, then requests liveness every 300 seconds with a 10-second
request timeout. Redirects and URLs with credentials/query/fragment are rejected.
No destination or raw network errors are logged. Shutdown cancels the task.
`/live` and `/ping` report process lifecycle, not Telegram/audio/database readiness.
Use only URLs you control and follow hosting policies. A self-ping cannot wake a
suspended process, override host termination or guarantee free-host uptime.
The optional Python API remains available but is no longer needed for self-ping.

Self-ping timings can be tuned with bounded settings:

| Setting | Default | Allowed seconds |
| --- | ---: | ---: |
| `KEEP_ALIVE_SELF_PING_INTERVAL` | 300 | 30–3600 |
| `KEEP_ALIVE_PING_TIMEOUT` | 10 | 1–30 |
| `KEEP_ALIVE_SELF_PING_START_DELAY` | 25 | 0–300 |

Valid integers outside the range are clamped; invalid/negative/overflowing input
uses the default. Resolved timings are logged without the destination URL.
Cancellation interrupts an in-flight request rather than waiting for its timeout.

## 47 selectable languages

Added 40 starter locales: Bengali, Gujarati, Kannada, Malayalam, Marathi, Odia,
Punjabi, Tamil, Telugu, Urdu, Nepali, Sinhala, Persian, Pashto, Hebrew, Indonesian,
Malay, Thai, Vietnamese, Chinese (Simplified), Japanese, Korean, Spanish, French,
German, Italian, Portuguese, Russian, Ukrainian, Polish, Dutch, Swedish, Norwegian,
Danish, Finnish, Greek, Romanian, Hungarian, Czech and Swahili.

These translate welcome text, main navigation and the language-selection flow.
Other messages, command documentation and the resource card currently use English
fallback. These are initial translations awaiting native-speaker review, not 40
fully translated command catalogues. Use `/lang` or the language button to select;
existing permissions and per-chat persistence remain unchanged. Embedded banner
text remains English. Existing seven language packs are preserved.

### Expanded translation catalogues

Seventeen new packs now include 5,826 additional translated messages from pinned
Fiona MIT catalogues: Bengali, German, Spanish, French, Indonesian, Italian,
Malayalam, Malay, Punjabi, Polish, Portuguese, Russian, Swahili, Tamil, Telugu,
Ukrainian and Vietnamese. Each expanded pack has 350–361 keys rather than only
14 starter entries. Missing messages still fall back to English; the English
catalogue has 1,081 keys. The other 23 new packs remain starter translations.
This is **not yet complete translation of all 40 languages**.

`TRANSLATIONS.json` records the source pin/hashes, imported keys and exact missing
keys for expanded packs. Attribution: `licenses/Fiona-AoiMusic-MIT.txt`.
Source translations and mobile/RTL rendering still need native-speaker review.

Translated help templates are now included for the same 17 expanded languages:
153 templates (nine categories per language), with command placeholder identities
checked against English. Seven categories use these helper templates directly.
Play and Playlist deliberately use corrected runtime message templates instead,
so those pages and appended Rust-specific help still need translation; their old
helper templates are retained as source material, not counted as live coverage.

The corrected runtime Play and Playlist help bodies are now translated in those
17 expanded languages too (34 additional messages). They preserve real command
identifiers, force-play's immediate-stop warning, channel behavior, autoplay,
instant streaming, radio and audio/video playlist distinctions. Native-speaker
review is pending; appended extra help and management help remain incomplete.


### Emoji default

Custom/premium emoji rendering is now **on by default** when `PREMIUM_EMOJIS` is
unset. Set `PREMIUM_EMOJIS=false` for normal Unicode compatibility mode. Existing
explicit `false` deployment settings remain respected: remove or change them to
`true` if premium rendering is wanted. This preference cannot grant Telegram bot
eligibility or guarantee client animation. Unicode fallbacks remain available;
permission/eligibility is not automatically detected.

### Fiona premium emoji packs

The shared renderer now prefers Fiona's pinned supplemental emoji packs (Summon,
Rijif, News and Nyxa), including button icon IDs. Known ordinary emoji in shared
HTML messages/captions are promoted to custom emoji before length limiting.
Existing custom tags, HTML attributes, code and preformatted text are preserved;
unsupported composed sequences stay Unicode. `PREMIUM_EMOJIS=false` still strips
custom wrappers and selects Unicode button icons. This is not a guarantee that
Telegram accepts custom emoji for your bot. Direct Teloxide sends, native rich
HTML tables, text inside images and unknown emoji are outside this conversion.

## 🛡️ Guardian — delayed media and edit deletion

Guardian is **off by default**, scoped to this bot and chat, and backed by MongoDB.
It handles photos, videos, voice notes, audio and documents, plus edited messages.

| Command (also accepts `.` instead of `/`) | Effect |
| --- | --- |
| `/setdelay 5m` | Set both edit and media timers |
| `/editdelay 5m` | Edits only; disable the media timer |
| `/mediadelay 5m` | Media only; disable the edit timer |
| `/setdelay off` | Disable both timers |
| `/guard on` / `/guard off` | Enable/disable Guardian |
| `/permit` / `/unpermit` | Reply to an identifiable user's message to add/remove a permit |
| `/permitlist` | Show permitted user IDs for this chat |

Durations require a suffix (`s`, `m`, `h`), from **60 seconds to 6 hours**. Configure
a timer and then enable Guardian. All commands, including permitlist, require the
bot owner, chat owner, or an admin with **both Ban users and Add admins rights**.
Anonymous/channel senders are rejected. Sudo/music-auth/approved status alone does
not grant access or exemption. Bot requires **Delete messages** rights.

Permits exempt users only from Guardian, not other moderation features. Disable
existing immediate anti-edit/media locks separately if delayed-only behavior is
wanted. Every settings/permit change invalidates older pending Guardian jobs in
that chat. Timers start when the qualifying update is observed; duplicate updates
and repeated edits do not extend that revision's first deadline. No backfill of
historical messages or offline updates discarded at startup is possible.

Pending jobs survive process restart. Before execution, current settings, permits,
revision and bot rights are rechecked. An atomic claim prevents duplicate worker
attempts; crashes after claim or unknown API results are **not retried**. This
favors avoiding stale deletion over guaranteed cleanup. At most 20 due jobs are
processed per two-second pass, so backlog/network delay can make deletion late.
Use one active bot consumer per token. Live Telegram/Mongo deletion acceptance is
still pending; do not enable in a production group before isolated testing.

### Streaming card styling

Now Playing separates its heading from metadata, shows up to72 title characters
and combines duration/type. Player actions keep blue navigation, green positive
controls and red Stop/Close; Autoplay OFF is blue and ON green. Callback actions
and Fiona player artwork are unchanged. Fiona's base emoji list adds147 source
pairs (85 glyph mappings beyond the supplemental packs); source hashes are recorded.
Telegram client support/eligibility still controls actual custom emoji and colors.

`@all` is a tag-all command (same permissions as `/all` and `/tagall`), not an
admin report. `@admin`/`@admins` remain report triggers. Tagging notices, batches
and shared moderation replies now use the same bounded premium-emoji formatting;
Unicode mode still works. Full group enumeration requires a functioning assistant;
the Bot API fallback may tag only admins/auth users, not every member.

### Verified native regression repair

The repaired source at `427cfce` passed GitHub Actions run `50619411652`: native
Rust suites in both Unicode/premium emoji modes, Guardian's isolated real-MongoDB
claim test, and the locked native release build. Live Telegram playback and
production Guardian deletion remain separate acceptance gates—not verified by CI.

### Safer tag-all sessions and `/tagstatus`

Only one tag-all session may own a chat at a time. `/tagstatus` shows active
confirmed-mention progress and cancellation state; the same existing tag-all
moderator permissions apply. `/canceltag` wakes the between-batch wait, but an
already in-flight batch may still finish. Recipient IDs are deduplicated; each
batch rechecks moderator permission and stops on unconfirmed delivery, without
retrying it. A final notice reports acknowledged mentions—not guaranteed user
notifications. Long content falls back to short ID mentions if necessary to keep
all links. Session state is process-local, not replayed after restart.

Saved media-note captions and explicit `/report` output now pass through the
premium/Unicode HTML boundary too. Images, unknown emoji and other direct paths
are not automatically converted. Keep `PREMIUM_EMOJIS=false` if your bot cannot
send custom emoji; permissions/eligibility are not granted by this preference.

### Antiflood controls (chat moderators)

- `/flood` — inspect settings (also `.flood`).
- `/setflood 7` — trigger at seven consecutive eligible messages.
- `/setflood off` or `/setflood no` — disable both detectors.
- `/setfloodtimer 10 30s` — trigger at ten messages from one user inside30s;
  `/setfloodtimer off` disables only this detector.
- `/floodmode ban|mute|kick|delete` — permanent action or delete-only.
- `/floodmode tban 3d` / `/floodmode tmute 1h` — temporary action.
- `/clearflood yes|no` — additionally delete the user's tracked flood messages.
- `/setfloodmode` remains an alias for `/floodmode`.

New setups default to **delete**. Counts:2–100; timer windows:1s–1h; temporary
actions:1m–365d. Existing fixed-window configurations keep their old behavior until
an admin saves an upgraded configuration. Settings require Mongo acknowledgement;
message counters are process-local and reset on restart/configuration change.
Admins, owner/sudo and approved users remain exempt. The bot needs Telegram delete,
ban/restrict permissions for the selected action. Cleanup is best-effort and
cannot delete messages it never tracked; live Telegram acceptance is still needed.

### Start video

`/start` now uses the requested MP4 by default. Override `START_VIDEO_URL` with a
Telegram-compatible MP4 URL or video file ID; set it to `off` to use the existing
`START_IMG_URL` artwork. Captions and keyboards are preserved. Telegram file IDs
are cached after successful sends, avoiding repeat origin fetches while the
process runs. First delivery depends on Telegram and the video host; no measured
speedup or live rendering is certified. Registration writes no longer delay the
first response. Timeouts are not automatically retried to avoid duplicate posts.


### Chisa media selection

Start and Help share `START_VIDEO_URL` (the selected MP4). Ping defaults to
`https://iili.io/Npq7fYdz.jpg`; stats and other static fallback cards use
`https://iili.io/UVmYMGJV.jpg`. The three generated start/help/stats PNGs were removed.
Fiona player rendering/assets are unchanged. `START_VIDEO_URL=off` uses the static
start/help fallback image. Existing explicit image environment overrides still
win; remove old `builtin:*` overrides, which no longer refer to packaged assets.
The code's fallback display name is Chisa; authenticated Telegram identity still
comes from getMe. Set the account's public name in BotFather to match if needed.
External URLs were not fetched/visually verified in this restricted workspace.

### Help grid and moderation additions

Help now shows22 categories in four columns (six category rows, last row partial),
with distinct resolved premium emoji IDs and the Unicode override retained. All
categories fit on one page, reducing paging round trips; no latency benchmark is
claimed. Navigation controls keep their separate row.

- `/unwarn` (reply or user ID): remove the latest warning, not all warnings.
- `/mute 30m` / `/mute 2h` (reply): timed mute; invalid numeric durations are
  rejected, not silently treated as permanent. Temporary range1m–365d.
- `/raid on|off`: opt-in **join-request shield**, requiring bot Invite users
  permission. Declines newly received unapproved requests while enabled. Owner,
  sudo and approved users are exempt (not automatically approved).

The shield does not stop direct invite joins, remove existing members, or drain
old pending requests. Mongo-confirmed settings survive restart; caches are local
and are not synchronized between replicas. These commands require chat moderation
permission. Live Telegram acceptance is not certified. The requested three-page
promotion-rights selector is **not implemented**; current promote/fullpromote
remain direct actions with their existing permission set, not all Telegram rights.

### AFK shortcuts and attachments

Use `/afk [reason]`, `.afk [reason]`, `/brb [reason]`, `brb [reason]`, or plain
`off [reason]`. Reply to a photo, video, GIF, sticker, audio, voice or document to
attach it. Protected content is excluded and attachments are reused **only in the
same chat**. Replacing AFK without a media reply removes the prior attachment.
Normal messages clear AFK. Reasons are optional and limited to300 characters.

Replies/mentions show name, duration and reason, with an attached copy if allowed.
Notices/copies are scheduled for deletion after3 minutes while the process runs;
cleanup is best-effort and needs permissions. Restarts lose AFK state and timers.
Original media and AFK confirmation/welcome-back messages are not deleted. No live
Telegram media acceptance is certified. Each event reports at most5 AFK users.

### Saved-message filters and greeting controls

Reply to a message with `/filter keyword` to save a same-chat Telegram source copy.
Supported entities/custom emoji/media/stickers are copied by Telegram; keep the
original message available. Only URL keyboards are accepted—callback/payment/
login actions cannot be safely replayed. Unsupported rich-message types, deleted
sources and protected content are not guaranteed. Explicit `/filter key text`
and legacy filters retain plain-text behavior. Button-markup syntax is not yet
implemented; save a message that already has supported URL buttons instead.

`/unfilter key` removes one. `/unfilterall` and `/removeallfilters` show a styled
confirmation bound to its requester, message, target chat and2-minute deadline.
Permissions are rechecked on click. Only unchanged snapshot contents are deleted;
new keys/changed contents survive. Identical-content remove/recreate is not a
versioned revision. Confirmation tokens are process-local and expire on restart.

`/welcome` now shows status and a text preview. `/cleangoodbye on|off` cleans the
previous goodbye; `/botperms` fetches current bot membership/rights. Named greeting
fillings: `{first}` `{last}` `{fullname}` `{username}` `{mention}` `{id}` `{chatname}`
`{count}` `{chatid}` `{botuser}`. Values are escaped and never recursively expanded.
Member count is fetched only if requested (`?` on API failure). Greeting media,
button-markup parsing, rich rules and universal rich-message preservation remain
unfinished. No CI run was inspected or awaited for this increment, as requested.

### Rich activity feed

Configure `LOGGER_ID` and use the owner-only `/logger enable` to opt in. The feed
includes `#New_Start` (every handled start), `#New_User` (first acknowledged Mongo
served-user registration), `#New_Group` (first acknowledged served-group
registration), bot-added/removed membership transitions, song queue acceptance,
transport-accepted playback, failed start requests, pause/resume/mute/unmute/seek,
and local call-tracking release. Startup/shutdown cards remain available.

Identity cards use the actual linked display name, available username and numeric
ID; cards use expandable quotes and premium/custom emoji with Unicode fallback.
Song logs contain bounded title, safe track ID, duration, requester ID and chat ID;
media/source URLs, raw request errors, credentials and search queries are not
forwarded. Obvious link/secret-like metadata is omitted. This is heuristic
redaction, not a guarantee that arbitrary user-supplied titles contain no secrets.
Protect access to the log destination: identities and song choices are sensitive.

Delivery is best-effort: at most 32 background sends, three-second event timeout,
no retry after ambiguous delivery, and no self-logging into the source chat.
Overload can drop events. Playback cards mean **voice transport accepted play**,
not independently verified audible output or a new track-correlated engine event.
Voice-layer hooks cover explicit play and auto-advance stream switches. A call
release records local cleanup, not certified remote departure. `/setlog` remains
a separate group-configured moderation destination (not the global logger toggle)
and now uses bounded background premium cards too.

First-seen deduplication is Mongo-backed and respects legacy served records;
offline/failed writes never produce a “new” event. Registration is not an audit
outbox: a crash between Mongo acknowledgement and delivery can lose the event.
No backfill, replicas-wide delivery guarantee, or live Telegram validation claimed.

Queue cards now use compact **Chat info / Requested by / Track details** sections
with chat name/ID/username, linked requester name/ID/username, resolved track title,
metadata source and one-based queue slot. Missing usernames show `—`. For channel
play, unavailable target names show `Unavailable`, never the origin group's name.
The footer describes the **requested** media mode and configured premium setting,
not verified playback or guaranteed premium rendering. Raw search queries remain
excluded. See [ShizuMusic review](docs/SHIZUMUSIC_REVIEW.md) for pinned source ideas,
license review, existing overlap and separately deferred feature candidates.

The Started Streaming caption uses three compact `▸` title/duration/requester
lines. Its four main transport buttons now keep readable Pause/Resume, Skip,
Replay and Stop labels as well as premium icons. Colors remain semantic: blue
pause/skip/replay/menu, green resume/playlist/progress and enabled autoplay, red
stop/close. Telegram clients that ignore button styles still show usable labels;
existing emoji/style rejection fallback, callback authorization, Fiona artwork,
progress ticker and menu actions are unchanged.

Player polish: paused panel refreshes and snapshots display a paused heading;
missing titles/requesters are explicit rather than blank, requester IDs link to
their Telegram profiles, and embedded control characters cannot split metadata
into extra rows. Live radio displays `LIVE`; absent finite durations use known
seconds or `Unknown`. Audio/video type labels no longer assume YouTube provenance.
These labels are translated in the original seven language packs; other starter
locales retain English fallback. Existing authorization and voice ownership are
unchanged. A static snapshot remains a snapshot, not a live player.

Empty `/play` requests now show a song-name/link or audio/video-reply usage prompt,
not the channel-loading template. The prompt uses the actual play variant;
`/stream` variants show direct-URL guidance. Invalid direct-stream input is rejected
before posting a searching message. `/channelplay` help fills its chat/command
placeholders. Normal `/play` still targets the current group; only `c`-prefixed
play variants use the configured channel destination.

### Safer manual deletion

- Reply with `/purge` for the inclusive replied-message → command range, or
  `/purge 50` for up to 50 consecutive message IDs starting at the reply (never
  beyond the command). The count includes the replied message; ID gaps are possible.
- Maximum **1000 IDs**. Oversized/invalid requests are rejected, not silently
  truncated; plan allocation is bounded. `/del` requires a reply and targets only
  that message, leaving the command available for context.
- Group/supergroup only; no private `/connect` deletion. Fresh bot delete rights
  and requester delete rights are checked before each batch (the existing
  owner/sudo exemption applies to requester rights, never bot rights).
- One operation per chat and four across this process, with a 30-second operation
  deadline; batches contain at most 100 IDs. A failure, uncertain timeout or
  unverifiable permission check stops the operation without automatic retries.
- Premium deletion reports distinguish API-accepted IDs, failed/unconfirmed IDs
  and unsubmitted IDs. Telegram does **not** return the actual number deleted;
  missing IDs can be silently skipped. Old/service messages have API restrictions.

The concurrency guard is process-local, not a distributed lease or durable job.
Cancellation/restart can lose the report; do not blindly repeat an uncertain
operation. New operational reports/denials are initially English; command help is
updated in the original seven packs. Native/API integration remains unverified.

### Confirmed lock changes

`/lock url photo` and `/unlock url photo` validate and deduplicate types, then
save known types in one MongoDB document update. Only an acknowledged save updates
the enforcement cache and produces a success reply. Unknown types are listed
separately; invalid/oversized input is rejected before writes. Offline storage or
unconfirmed writes preserve the previous local state and show a translated warning.
`/locks` displays this process's last-confirmed cache, not a fresh database audit.
The existing `all` lock remains a single lock type, not a batch expansion.

Lock writes use 64 bounded local mutex stripes to serialize same-chat publication;
this is not cross-replica coordination. Legacy lock documents remain readable and
updatable; new documents use deterministic IDs. Imported lock counts now include
only confirmed saves. Other imported settings/notes/rules still have their existing
persistence limitations; this is not a transactional whole-backup import upgrade.
After an ambiguous network failure, durable state may differ from local state;
reconcile with storage before relying on enforcement. Native MongoDB validation
is still required before merge.

### Sticker tools (first increment)

Open `/stickers` or the **Stickers** Help category (four-column layout retained).
Reply to a same-chat sticker with `/stickerid`, `/stickerinfo` (alias `/stinfo`), or
`/getsticker` for a **static** PNG document. Info includes format, emoji, dimensions,
size, IDs and a validated pack button; custom emoji packs use `addemoji` links.
`/getvideo` accepts a replied Telegram animation whose existing container is MP4;
it reuploads the same bytes as video, it does not transcode genuine GIF files.

Protected messages/chats and cross-chat sources are refused. Download buffering
is enforced while writing (8 MiB), metadata/download/upload stages have timeouts,
and two semaphore slots bound active work. PNG decoding runs on a blocking worker
with 512px dimension and 16 MiB decoder-allocation limits; capacity remains held
by the worker if its awaiting handler is cancelled. Converted files stay in memory.
No URL fetch, external media service, shell command or new dependency was added.

**Not implemented:** `/kang`, `/unkang`, `/getvidsticker` WebM conversion, and
`/mmf` meme rendering. Pack ownership/consent, bounded conversion, text/font layout
and integration tests are required before these can be advertised. Help and
operational notices in this increment are English. Native tests and live Telegram
interoperability have not been executed; do not treat local source checks as proof
of a working deployment. MP4 detection checks the container signature, not full
bitstream validity; Telegram may still reject a malformed upload. Delivery timeouts
are uncertain and are not automatically retried. File IDs are intentionally shown
to the invoking chat; use a private chat for sensitive unprotected stickers.

### Quotly — local message quotes

Reply to a **text/caption** message with `/q`, `/q #FF5733`, `/q blue` or `/q random`.
`/q r` adds a short replied-to-text preview **only when Telegram includes that
nested message**; normal reply updates often omit nested replies. Missing previews
are reported, never fetched from an external quote service or invented. Combine
options, for example `/q r blue -anim -bounce @Person`. `/quotly` and the Help
category describe supported options.

- `-anim` creates a two-second, 15fps VP9 WebM video sticker. Optional `-slide`,
  `-fade` (default), `-pop`, or `-bounce` selects the effect. One effect only;
  effect flags without `-anim` are rejected. FFmpeg with libvpx-vp9 is required
  (the root Dockerfile already installs FFmpeg). Encoder filters/paths are fixed,
  never constructed from message text or run via a shell.
- `-img URL` downloads a direct HTTPS PNG/JPEG/WebP background from **iili.io**,
  **files.catbox.moe**, or **raw.githubusercontent.com** only. Redirects, proxies,
  credentials, query strings, fragments, custom ports and other hosts are refused.
  DNS must yield public IPv4; that address is pinned to the TLS request, and
  private IPv4 results are rejected. IPv6-only hosts are not supported. Downloads
  are bounded to 2 MiB and decoded images to 2048px/16 MiB allocation limits.
  The image is a frame around an opaque text panel so it cannot erase text contrast.
- `@username` adds **requested attribution (unverified)**, without replacing the
  actual source sender/chat and numeric provenance. No user lookup/identity claim
  is made. The label is fitted so its unverified marker cannot be clipped.

Configured bot owners (not sudo by default) may use:
`/qt custom text -bg black -color #FFFFFF -size 22 -bold -anim -pop -u @Person`.
`-img URL` is also supported. Sizes are 16–28; foreground/background combinations
require readable contrast. Custom text is visibly labelled **CUSTOM QUOTE** with
the creator's numeric owner ID. Requested attribution is still visibly unverified.
`/q` uses the actual source sender/chat and message ID, not a forwarded message's
alleged origin. Rendered quotes are not identity verification.

Rendering is local: fixed 512×512 output, at most 600 characters, bounded line
layout and two quote jobs. Existing fonts are reused, with no external quote API
or avatar lookup. Protected/cross-chat sources and protected previews are refused.
Literal text is drawn, not interpreted as HTML; formatting entities are not
reproduced. Wrapping normalizes horizontal whitespace. Unsupported glyphs/complex
shaping, overlong text and overwide words are rejected rather than silently removed
or clipped. Unsupported display names use a generic label plus numeric provenance.
Help/notices are initially English.

Static PNG is capped at 512 KiB; WebM at 256 KiB, with at most 30 frames and one
encoder/filter thread. Encoding has a ten-second timeout, kill-on-drop subprocess
handling and a private temporary directory removed on success/error/cancellation.
Upload timeouts are uncertain and never automatically retried. Native Rust tests
and live Telegram interoperability still need validation. A separate opt-in local
integration test (`QUOTE_TEST_FFMPEG=/path/to/ffmpeg python3 -m unittest discover -s
scripts -p test_quote_encoder.py`) encodes/decodes every real FFmpeg effect; it is
not a substitute for Rust renderer/transport tests or deployment validation.

### Global Actions — configured owners

`/gmute` / `/ungmute` and `/gban` / `/ungban` accept a reply, positive
user ID, or freshly verified resolvable private `@username`. `/gmuted [page]`
and `/gbanned [page]` (`/gbannedusers`) list policies. `/globalactions` explains
the controls; `/globalstatus ID` inspects fences and recorded ban counts.
All commands, including the “dev” `/ungmuteall` and `/ungbanall`, require a
configured owner. Bulk clearing requires a one-use, owner/chat/action-bound
confirmation within 120 seconds and skips changed snapshot revisions.

Mute auto-deletes new/edited group messages where Telegram permissions allow;
it does not set Telegram restriction permissions. Ban attempts known served
groups and future messages, not every group on Telegram. Unban disables the
policy and targets only acknowledged bot-applied bans in its ledger. Existing
bans are not adopted; a later manual re-ban cannot be distinguished.

Mongo stores policy revisions and a token-fenced pending/applied action ledger.
Unknown outcomes stop further requests, retaining the fence for operator review;
there is deliberately no automatic retry/takeover or blind recovery command.
Owners, sudo users and this bot are protected targets. Use one isolated Mongo
database and one active bot process: enforcement caches are process-local, not
cross-replica coherent. Limits: 1,000 served records, 500 list/bulk policies,
30 rows per page, 45-second fanout scheduling budget (in-flight work can extend
it), and 50-second bulk scheduling budget. Permission skips and deadlines mean
partial coverage, not an all-groups guarantee. Mongo driver waits can extend
these scheduling budgets. Join-only events are not a separate ban trigger.
See [Global Actions acceptance and limitations](docs/GLOBAL_ACTIONS.md).

#### Easier quote and global-action controls

- Reply with `/q -bounce` (no extra `-anim` needed), or
  `/q -bg white -color black -size 26 -bold`. `/q -reply` aliases `/q r`.
- Quote bodies wrap long tokens without dropping characters, auto-fit down to
  size 16, and center short text vertically within the body area. Plain stickers
  have transparent rounded corners; image frames keep their readable opaque panel.
- Owner custom text can use `/qt -bg black -- Text containing -literal flags`.
- `/gmute 123456789 repeated spam` or a reply with `/gmute repeated spam`
  stores an optional one-line reason (240 characters). The same syntax works for
  single unmute/ban/unban commands. The last supplied reason appears in status;
  automatic enforcement does not replace it. Do not include sensitive information.
- Mutes get a focused policy receipt. Ban receipts distinguish policy state from
  coverage, flag stopped/partial attempts, and show up to five group notes.
  `/globalstatus ID` works during fanout and includes up to ten recorded group IDs.
- `/q help` and global command `help` show example-first usage without mutations.

These are local implementation changes, not a claim of live validation or complete
emoji/complex-script support. Deployment still requires native and integration gates.

### Assistant control panel (configured owners)

- In private: `/assistants [page]` lists eight configured slots per page;
  `/assistant INDEX` shows local health, connection presence, approximate counters
  and next steps. Sessions and cross-group identifiers are never displayed.
- In a group: `/assistantcheck [INDEX]` observes the active call's assistant, falling
  back to the existing sticky assignment. An explicit index changes only the
  diagnostic target, never the assignment. Membership/permission reads are bounded;
  API refusal/timeouts remain **unknown**, not assumed permission.
- `/assistanthelp` explains the panel. English Dev help links to these commands.

Read-only by design: no account joins/leaves, forced health, reconnections or playback
changes. Healthy flags are local observations, not a successful voice/audio test.
Fleet inspection requires a private chat even for owners. No new persistent state
or credentials are collected. Native and live integration verification remain gates;
see [architecture, acceptance and limitations](docs/ASSISTANT_CONTROLS.md).

#### Chisa player presentation

Live player captions and `/player` snapshots share a Chisa heading, bold linked
track title, monospace duration, italic stream type and linked requester inside the
existing compact blockquote layout. Semantic button colors and callback IDs are
unchanged. Fiona's sleeve/vinyl artwork layout is retained, with Chisa text replacing
the old displayed brand. A versioned artwork cache key prevents reuse of old-brand
cards without deleting existing cache files. Existing sent Telegram messages are
not retroactively edited; new cards/normal panel refreshes use the updated presentation.
Remaining translated display branding and the web greeting also use Chisa; technical
package/repository IDs, attribution and the keepalive user-agent remain unchanged.

### Language improvements and new starter packs

Chisa now discovers **50 language catalogues**, including new Bulgarian (`bg`),
Slovak (`sk`) and Filipino (`fil`) starter screens. Player headings, metadata labels,
source types, duration fallbacks and core transport controls are translated in the
40 previously incomplete packs and the three new starters. The original seven
player packs are retained. New translations are drafts awaiting native review.

Message lookup falls back to English for blank or incompatible numbered placeholders.
Missing translations are not padded with English copies. An executable locale audit
checks YAML duplicates, blank/non-string messages and argument identities. See
[coverage, audit instructions and remaining English UI](docs/LANGUAGE_COVERAGE.md).
This is not a claim of complete translation, native rendering or complex-script
support in locally drawn artwork/Quotly.

#### Default support and updates

The **Support** button defaults to **[@ChisaSupport](https://t.me/ChisaSupport)**;
the **Updates** button defaults to **[@ChisaUpdates](https://t.me/ChisaUpdates)**.
No setup is needed when these environment variables are absent/blank. Existing
`SUPPORT_GROUP` (support) and `SUPPORT_CHANNEL` (updates) settings still override the
defaults; unset old deployment values to use the new defaults. `@username`, `t.me/`
and full URL forms retain their existing normalization behavior. Channel ownership
and availability have not been verified.

All 43 expanded/starter language packs now also include localized replay, playlist,
menu, suggestions, autoplay states and Support/Updates labels. Existing original
packs retain their controls and get a clearer updates-button label. Remaining
English help/features and native-speaker-review limitations are unchanged.

#### Public start-panel privacy

The normal `/start` keyboard has four compact rows: Add Me; Updates + Support;
Language; Commands. The Dev/owner-profile button is omitted for every locale and
for all configured-owner lists. The language control now has an explicit primary
style, like the other navigation buttons. Owner authorization, Dev help and privileged
commands are unchanged; removing a public profile link is not an authorization change.
Existing sent welcome messages are not bulk-edited; send `/start` again for this layout.

The approved English start copy keeps “Your group. Your soundtrack.” and Chisa's
existing identity, separates playlist and welcome/AFK details, and groups features
inside an expandable blockquote. The greeting and Commands prompt remain outside.
Translated start messages retain their own text; the Dev-free keyboard is shared.

#### Mobile music-room player UI

The player now separates Chisa/status, a bold linked track heading, compact
metadata and Up Next. Six keyboard rows provide progress; pause/resume + skip;
replay + stop; playlist + autoplay; controls + suggestions; close. Two-button
transport rows leave more room for translated labels. Existing callback IDs,
authorization and Fiona artwork are unchanged. This uses the existing rich Bot API
transport, not a newly integrated Richgram library. Stop remains danger/red with
custom emoji `6066654031588107383` and a readable ⏹ fallback in plain mode.
Paused progress uses a distinct primary style; invalid/non-finite progress never
looks like a completed track. Native layout cases cover every loaded locale and
both pause/autoplay states, but remain unexecuted without a local Rust toolchain.

Automatic queue advancement/autoplay now publishes through the same rich panel
manager/client as manual playback, rather than a separate legacy text/emoji-only
notification. It therefore shares the card renderer, six-row controls, Stop icon,
localization, old-panel replacement and live ticker. A UI delivery failure does not
retry playback or send a duplicate legacy fallback. A best-effort current-track
check suppresses already stopped/replaced tracks; this is not full playback fencing.

Player metadata now uses registered premium music, duration and requester icons,
with normal emoji fallback when premium mode is disabled/unavailable. Up Next
metadata also uses the registry; only template icons are upgraded, never user
names/titles. The English empty-queue footer is shortened to “Queue empty · /play”.
Other locales retain their translated footer text and the same placeholder contract.

### Release checks use Chisa's repository

`/update`, `/up` and `/gitpull` now check the latest accessible published release of
`GITHUB_REPO`, defaulting to `Beasgohan-code/Multi-MusicBot`. Both `owner/repo` and
public GitHub HTTPS URLs are accepted; credentials, queries and foreign hosts are
refused. `UPSTREAM_REPO` is not consulted for release checks; provenance stays intact.
Set `GITHUB_REPO=Beasgohan-code/Multi-MusicBot` in an existing deployment if it still
has an old explicit override. The example uses slug form for start-script compatibility.

A release check **does not install a binary or restart**. The prior restart could
merely relaunch the cached executable, so it was not a reliable update mechanism.
A missing/inaccessible release gives a clear result without falling back to someone
else's repository. Deploy the desired source branch/release through your host.
The displayed package version is not proof of the deployed Git commit. No live
release lookup, installation, restart or deployment is performed by these edits.

#### Rich Up Next preview and complete button styling

Up Next now has its own blockquote preview within the same player caption: localized
heading, bold linked next-song title on a separate line, code duration and premium
requester/time icons. Empty/autoplay states have distinct queue/sparkle icons.
No second Telegram message or extra playback operation is created. A one-tap Queue
button now sits beside Close; existing callbacks and authorization remain unchanged.
All controls-menu navigation buttons now have explicit colors and custom emoji too.
Native cases cover rich/plain payloads for every main/menu button, but remain
unexecuted here; visible colors/custom emoji depend on Telegram bot/client capability.

Release-check errors distinguish GitHub's explicit 429/rate-limit-exhausted 403
responses from other 403 access refusals. No cause is invented for a generic 403;
no automatic retry or restart occurs. Failure replies include the validated
repository's releases-page link. A blocked API check does not prevent inspecting
GitHub manually or deploying source through the host. Pushing code does not update
an already-running deployment; older messages can persist until the new build runs.
