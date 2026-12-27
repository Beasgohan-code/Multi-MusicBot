# AoiRustTgMusicBot replacement

## What changed

At the owner's explicit request this project now contains the complete tracked
source of [MrZyro/AoiRustTgMusicBot](https://github.com/MrZyro/AoiRustTgMusicBot),
pinned to `ec4444f3cd65c477fa006688f8546708d8539445`. All 79 upstream files were imported byte-for-byte. Original SHA-256 hashes
and subsequent intentional branding patches are recorded in `UPSTREAM.json`.
Upstream attribution and source-origin comments are preserved; visible branding
is now Multi MusicBot. Cargo.toml declares
MIT; the pinned repository has no standalone LICENSE. This import does not
assert licensing rights for every asset/dependency or replace upstream credits.

The previous TypeScript/Python platform, Playeon WebApp, dashboard, Nginx gateway,
legacy acceptance documents and tests are removed from the working tree. They
remain recoverable in Git history through commit `b7d2c92`. Old test counts and
security/health fixes do **not** apply to this replacement. There is no clone
factory or browser music dashboard in this application. Runtime remains Rust;
the optional Python script is only a source-import verification tool.

## Render setup

`render.yaml` uses the original root Dockerfile, builds the default native voice
features and launches the compiled Rust binary directly (not the upstream
`start` helper's optional binary downloads). It binds the upstream Axum server
on `0.0.0.0:$PORT` and uses `/health`; one instance only. Do not run the former
service and this replacement concurrently using the same Telegram token/session.
Stop the previous consumer before starting this one. Blueprint creation/settings
changes have not been applied to any live service. Review current Render build,
resource, networking and persistent-storage availability before deploying.

Set runtime secrets privately in Render: API_ID, API_HASH, BOT_TOKEN,
STRING_SESSIONS (a valid authorized user-account session), MONGO_DB_URI,
OWNER_ID, LOGGER_ID and MEDIA_API_KEY. See `.env.example` for optional settings.
Use a separate test Mongo database in the URI; upstream defaults to `queen` and
hydrates existing state. Do not point a test deployment at production data.
The default media service is an external upstream dependency: operator access,
authorization, costs and availability are not verified. Use authorized media
only. Never commit `.env`, sessions, credentials or real cookie files.

Start the group's voice chat, grant the required bot permissions, and authorize
an assistant account before testing `/play`. A public `/health` success reports
process/voice counts and compiled feature presence, **not** proof of assistant
connectivity, media access, native voice readiness or successful playback.
Downloads/cache are ephemeral in this blueprint; Mongo holds the upstream DB
state. No Redis requirement or old ROOM_JWT_SECRET configuration remains.

## Verification and acceptance

`python3 scripts/test_import.py`: 4 offline contracts (79 upstream/patch hashes,
Render/native build/wildcard binding, previous app removal). Missing manifest
and blueprint were observed RED before adding them. These are static tests, not
Rust compilation or integration substitutes.

This sandbox has neither Cargo/rustc nor Docker installed, and outbound access
does not include crates.io, native build downloads or Telegram. Consequently
`cargo test`, native release build, Docker build/run and live playback are
**NOT RUN**. No fake binaries, stubbed native dependencies or mocked playback
were substituted. Shell syntax of the upstream startup helper is checked only;
the helper is not executed.

Required on a suitably provisioned runner before claiming readiness:

1. `cargo test --locked` and `cargo build --locked --release --features voice-native`.
2. `docker build -t multi-musicbot .` and start with private runtime credentials.
3. Confirm health/metrics access controls, invalid/revoked assistant behavior,
   Mongo/network failures, stop/restart, and no duplicate consumer ownership.
4. With authorized media and a test group: confirm actual join, audio/video,
   queue/skip/end/leave and recovery. Upstream ignored integration tests require
   credentials; review them before `cargo test -- --ignored` (external effects).

The original README's production/feature claims are upstream claims, not new
acceptance evidence. Tenant isolation, durable queue/recovery, permissions,
secret/log handling and external media behavior have not been security-audited.

## Local branding changes

Visible health landing text, startup message, panel/thumbnail fallback names,
README heading and translated moderation actor labels now use Multi MusicBot.
A branding contract failed before these changes and passes afterward. External
Aoi API/hosting domains and provider error labels, Cargo binary/module names,
configuration/session identifiers and source attribution remain unchanged to
avoid misleading users or breaking compatibility. This is not a license/credit
erasure or a runtime feature improvement. Cargo/Docker/live tests remain NOT RUN.

## Offline preflight upgrade

Run `python3 scripts/doctor.py` against privately configured runtime environment
variables before deploying. It never loads .env or contacts external services.
Its stricter syntax/operator recommendations do not change Rust loader behavior.
See COMPARISON.md for Python/Rust source findings, exclusions and acceptance
limits. The offline suite now has 13 passing cases; native/live gates remain open.

## Fiona-inspired player and mobile help polish

Reviewed Beasgohan-code/Fiona at 3a56002f9ed74d209c5ea2e1a4008b29c848a410
(player panels and card tests). The existing Rust bot already sends a 1280x720
artwork/avatar photo card with a text fallback, queue preview and live progress
buttons. This increment refines that implementation rather than adding another
competing player or importing Fiona's Python/waifu stack. Existing artwork,
fonts, avatar behavior and thumbnail renderer remain unchanged.

Transport priority is now pause/resume, skip, replay, stop. The primary menu
precedes discovery; stop/close remain danger-style actions. All callback payloads
and authorization handlers are preserved. Caption and next-track fields are
bounded by Unicode characters before HTML escaping, and title links are only
rendered for HTTP(S) URLs without embedded credentials. Duration labels no longer
append a misleading “minutes” suffix to formatted timestamps/live labels.

The supplied screenshot is a help-category UI, not a player image: help now uses
two columns and five rows per page with success-style category buttons. All 21
existing categories remain, over three pages, retaining previous/next/back/close
behavior and translations. No unimplemented screenshot categories are advertised.
Telegram client/version/theme determines actual button color and custom emoji
appearance; exact screenshot styling cannot be guaranteed by the bot.

Three new static contracts failed before implementation and pass afterward.
The offline suite now has 16 passing cases. Rust tests were added for escaped,
bounded/Unicode titles, invalid/custom/credential-bearing links, paused styling
and transport payload preservation; existing grid/order expectations updated.
Those Rust tests are NOT RUN locally (Cargo absent), and Telegram visual/live
interaction acceptance is NOT RUN. The earlier user-provided Render logs prove
native release/image build for the earlier deployed revision only, not these
new source changes or successful playback. Mongo TLS connectivity remains a
separate deployment issue; this UI increment does not resolve it.

## Bundled rich-screen artwork

Added three original AI-generated, dark navy/mint/violet PNG banners in
`assets/ui/`: Start (welcome), Command Center (help), and Bot Insights (stats).
They are decorative identity artwork, not live status displays. They contain no
fabricated metrics or healthy/online claims. Artwork is not copied from Fiona.

Start, private/help deep links, help, stats and ping now default to their matching
bundled banners. They use existing rich captions, styled keyboards and callbacks.
The three fixed built-in assets are embedded in the binary at build time, sent
via multipart, then cached by Telegram file ID. Unknown builtin keys return an
error; config cannot request arbitrary local files. Existing HTTP image overrides
remain supported. HELP_IMG_URL is a new optional independent help override.
Existing image failures still use the tools layer's text/keyboard fallback.
No additional service, remote image host, runtime secret or dependency is needed.
Docker already copies assets before compiling, so include_bytes paths are present.

This is a main-screen pass, not a claim that every moderation/error message has
been redesigned. Existing short confirmations and errors remain text for clarity;
player-generated artwork is unchanged. Settings/help callbacks continue editing
captions normally; they do not replace media every time a category is selected.
Telegram client support controls styled-button/custom-emoji appearance.

One static wiring contract failed before implementation; 18 offline checks now
pass, including PNG signature, Telegram image dimensions/size and default-route
wiring checks. Native tests cover built-in PNG selection, unknown/path rejection,
config defaults and HELP_IMG_URL override; these are added but NOT RUN locally.
Shell syntax/diff checks pass. No Rust compiler or Docker is available locally;
Telegram upload/file-ID invalidation/text fallback and visual acceptance need a
live test after Mongo connectivity is restored. Prior Render build success applies
to the earlier revision, not this increment.

## Correction: actual Fiona player image renderer

The earlier UI change only reordered buttons; it did not deliver Fiona's player
image. After the user's correction, fetched Fiona's actual thumbnails.py and
now_playing_base.png at 3a56002f9ed74d209c5ea2e1a4008b29c848a410. The fetched
PNG SHA256 equals the already bundled PNG (62d5b953b84580fbdf84cb4ded61952eba8e3768c2b2186022db9ecf32d0f1c8).
Crucially, Fiona's active player no longer draws that PNG: it procedurally renders
a sleeve-and-vinyl poster. Replacing the identical PNG would change nothing.

The active Rust renderer now adapts that actual layout: 390px album cover on the
left, vinyl behind it, dark blurred artwork background, right-side two-line title,
artist, duration chip, requester and decorative waveform. This supersedes earlier
notes that thumbnail rendering was unchanged. Existing player upload and text
fallback paths remain. No new AI-generated player banner was substituted.

Differences are explicit: Multi MusicBot branding; Rust image/font primitives
rather than Pillow; deterministic FNV-based geometric fallback rather than Fiona's
SHA/HSV fallback; no hard-coded AUDIO label on video; no bot-avatar circle (Fiona's
new player omits it). Not a pixel-identical port. Preserved fetched MIT notice in
licenses/Fiona-AoiMusic-MIT.txt. Existing PNG retained for upstream provenance.

One active-renderer static contract observed RED then PASS. All 19 offline checks
pass. Added native deterministic-fallback/track-specific PNG assertions alongside
existing 1280x720 render test, but native tests/build/visual output NOT RUN locally
because Cargo is absent. Must verify this revision's Render build and Telegram
player before accepting visual parity. The added Start/Help/Stats banners remain
separate screens, not replacements for album-driven player artwork.

## Normal emoji compatibility fallback

Normal Unicode emojis are now the default. Set PREMIUM_EMOJIS=true explicitly
only if the bot is eligible for custom emojis. This is operator-selected mode,
not automatic per-viewer Premium detection or automatic retry on Telegram API
rejection. A viewer not having Premium is not itself proof the bot cannot send
custom emoji. Eligibility and client rendering must be tested separately.

Central pe() rendering returns plain Unicode by default; custom mode retains the
original IDs and HTML fallback text. Shared keyboard serialization replaces
custom icons with visible Unicode text, removes icon_custom_emoji_id and preserves
callbacks, URLs and button style. Icon-only player buttons no longer serialize
as invisible text in normal mode. The source keyboard is not mutated; repeated
serialization does not stack prefixes. Unknown custom IDs use a music-note
fallback. Styles are independent of emoji mode and remain Telegram-client dependent.

Two static wiring checks observed RED then PASS. All 21 offline checks pass.
Native tests cover normal/custom body rendering and serialization, nonempty
registry fallbacks, action/style/URL preservation and non-mutation. Native tests
are added but NOT RUN locally (Cargo unavailable); live Telegram delivery and
Premium eligibility rejection handling remain unverified. Set the flag false
and restart if custom emoji sending is not supported. This does not rewrite
arbitrary externally supplied raw tg-emoji HTML outside the central helper.

## LOGGER_ID delivery fix (Fiona comparison)

Root cause: the inherited Rust code loaded LOGGER_ID and persisted /logger state,
but no sender referenced logger_id outside config. Thus setting an ID, or even
turning on /logger, could not produce an activity message. Fiona's play_logs has
an actual sender gated by its logger switch; its /logger toggle alone is not the
sender. Reviewed Fiona utils/logger.py and plugins/sudo/logger.py at the recorded
UI reference revision. No code was copied for this sender.

Added minimal rich activity cards for bot authentication, explicit logger-enable
test delivery, and the three successful queue-enqueue paths. Cards deliberately
say queue acceptance, never successful playback. Logging stays OFF by default:
owner/sudo uses `/logger enable` (or `/logger on`), `/logger` to view status, and
`/logger disable`. Enabling again attempts another test; it is not a claim that
the destination received it. Existing permissions and Mongo setting storage remain.
Translated logger notes now describe minimal events, not forwarding private queries.

Set the numeric LOGGER_ID, add the bot to that group/channel, and grant send-message
permission (channel administrator/post-message permission for channels). Restart
for env changes. Enable logging as owner/sudo after startup. Missing destination,
disabled logging and queue events originating in the log chat are suppressed.
Each send is bounded to 3 seconds, no retry; a timeout leaves delivery unknown.
Failure emits a fixed console warning, not raw response/URI/token text. Best-effort
logging can add up to 3 seconds to an enqueue response, does not roll back a queue,
and is not a durable audit/outbox. No raw queries, requester identities, track/media
URLs or secrets are forwarded; only fixed event text and numeric chat/position.

If Mongo connection fails during startup, the bot cannot authenticate/run its
commands and no Telegram startup log is expected; inspect Render console logs.
No automatic forwarding of console diagnostics, errors or all moderation events
is added. Startup messages only occur when logging is already enabled.

Two static logger contracts observed RED then PASS; all 23 offline checks pass.
Native tests added for destination/disabled/self-event suppression and fixed card
format, NOT RUN locally. Telegram permissions, successful delivery/failure/network
handling and Mongo persistence NOT RUN live. Earlier Unicode-default fallback is
unchanged; PREMIUM_EMOJIS=false/unset uses normal emojis for centralized UI. This
new sender uses ordinary Unicode irrespective of premium mode.

## Start panel cleanup

Removed the repository/source-link button from the private /start keyboard.
Repository configuration, source history and licensing/provenance files remain
intact; this is a UI change, not concealment of source origin. Commands, Add to
Group, support/channel links, language and optional owner contact remain. If no
owner is configured, no empty owner row is emitted; Commands stays reachable.
Group /start had no repository button and is unchanged. Existing messages are
not edited retroactively: send /start again after deployment for the new panel.

One static start-panel contract observed RED then PASS; all 24 offline checks
pass. Native assertions updated for no repository URL, retained owner contact,
no-owner row omission and Commands callback reachability; native tests and live
Telegram appearance NOT RUN locally. No new build dependency or runtime setting.

## Player snapshot and reference comparison increment

See COMPARISON.md for pinned Fiona, Kafka master and Nobara master findings.
Player aliases now offer an explicitly static image snapshot for engine-active
queues, without taking over the primary ticking panel or adding cross-chat
transport controls. Queue commands retain their existing UI. Shared image/text
delivery is reused. No Kafka/Nobara code was imported or new runtime dependency
introduced. 25 offline tests pass; native/live verification remains open.

## Honest, lightweight /ping

Supersedes the earlier Ping banner behavior: /ping, /alive and /aalive now send
a small text probe, time its Telegram API send/acknowledgement and edit it into
a rich text status card. No image upload or host-wide CPU/memory/disk scan is
performed by this command. Start/Help/Stats banners and /stats remain unchanged;
PING_IMG_URL is retained for config compatibility but /ping no longer uses it.

The measurement is labeled text API round-trip, not ICMP ping, playback latency,
callback latency or end-to-end command latency. It excludes update dispatch,
formatting, final result edit, image delivery and resource scanning. Initial
connection setup/TLS and Telegram processing may still affect the measured text
request. We do not promise a smaller result or claim improved network speed.
Uptime is process time only. The misleading duplicate callback number and
unscoped resource percentages are removed in all seven status templates.
If the initial text fails, no invented latency result is produced (fixed console
warning). If the result edit fails, a separate text send is attempted; failure
of that send is best effort. No retry of the probe and no new timeout policy.

All three new static contracts observed RED before implementation and PASS after.
28 offline checks pass; shell syntax and diff checks pass. Native interpolation
test added for all seven language status templates, NOT RUN locally (Cargo absent).
Live Telegram latency comparisons, failed edit/probe handling and Render build
for this revision remain NOT RUN. This is reduced /ping work and more accurate
reporting, not a fix for slow audio or a general resource/performance benchmark.

## Rich UI compatibility upgrade (Rust, not a Python SDK import)

Reviewed Badmunda05/nextgram README at b2e7f2516f5b78e07971dc940c785c13a9714352:
it installs via pip, requires Python 3.10+/httpx and exposes Python framework
adapters. Its richer widgets require compatible clients and its README does not
claim live verification of HTTP rich edits. It is not a Rust Telegram SDK. No
Nextgram/Richgram package, undocumented widget endpoint or second runtime was
added; this bot continues using the existing Rust Bot API rich-message client.
This is not a claim that the Python SDK or all its widgets are integrated.

Fixed a real remaining normal-emoji compatibility gap: localized Start/help and
other strings contain literal tg-emoji tags, bypassing pe(). Translation lookup,
legacy Markdown conversion and shared send/edit text/caption truncation now
remove only custom-emoji wrapper tags when PREMIUM_EMOJIS is false/unset. Inner
Unicode emoji/entities, bold/blockquote/link formatting and placeholders remain.
Premium opt-in leaves wrappers/IDs unchanged. Normalization also runs before the
short-message early return and before length limiting. It is idempotent and is
not a general HTML sanitizer. No translated strings or custom IDs were deleted.

Direct translated Teloxide messages benefit from lookup normalization; shared
rich sends/edits additionally normalize their payloads. This does not promise
rewriting every arbitrary manually assembled external HTML string sent outside
these paths, auto-detecting viewer capability or retrying Telegram rejections.
Malformed/empty emoji content cannot be reconstructed from absent fallback text.

Two new static contracts observed RED before implementation and PASS afterward.
30 offline checks pass; shell syntax and diff checks pass. Native tests added
for Unicode fallback, premium preservation, uppercase/unknown wrappers, escaped
literal text, idempotence and localized Start lookup across seven languages.
They are NOT RUN locally because Cargo is absent; current-revision Rust build,
actual Telegram custom-emoji rejection and rendered output remain open gates.
No network speed, full feature parity or production-readiness claim is made.

## Structured activity cards and optional keep_alive.py

Replaced the plain authentication paragraph with a shared escaped heading +
key/value card: Telegram | Connected, Runtime | Rust, Playback | Not checked.
Activity-enabled and queue-accepted cards use the same layout. This is an
independent Rust fallback renderer using bold and blockquotes, NOT native h1/table
widget support or integration of the Python Richgram/Nextgram SDK. The startup
signal is still emitted after get_me only; it is not a promise of assistant/voice
readiness. Fixed event labels currently use English, as the earlier logger did.

Rechecked Nextgram's public README; it shows rich_heading/rich_kv_table helpers,
but notes compatible-client requirements and unverified live HTTP rich edits.
Official Telegram formatting page fetch returned HTTP403, so no new Bot API
support claim was inferred. Existing supported payload paths are preserved.

Added optional standalone keep_alive.py to probe the existing Rust /health endpoint
once using Python stdlib. It is NOT a second web server, self-ping loop, production
Python dependency or anti-sleep guarantee. HEALTH_URL selects an operator-provided
HTTP(S) endpoint; absent it, loopback:$PORT (8080 default) is checked. URL-embedded
credentials/query/fragment and redirects are rejected. Probe has a 5-second socket
timeout, bounded 64KiB response and requires HTTP200 with ok=true/runtime=rust.
It prints fixed messages and does not echo URLs, credentials or server bodies.
DNS/OS timeouts can exceed socket timeout, so this is not a strict wall-clock SLA.
Process health is not dependency or playback health; the schema test is not an
authenticity/security guarantee for an untrusted remote endpoint.

Two heading-card wiring cases observed RED then PASS. 37 offline tests pass,
including five actual loopback HTTP/CLI probe cases (success, failure status,
invalid/oversized JSON, wrong schema, redirects and invalid/credential URLs).
Native escape/layout assertions added and logger expectations updated, but Rust
build/tests and Telegram visual delivery are NOT RUN locally (Cargo absent).
Shell syntax/diff checks pass. No Render production settings were changed.

## Offline-update replay fix and classic /ping restoration

User reported commands sent while the bot was off replaying in bulk. Telegram
holds pending updates; the default polling startup consumed them. Before starting
the dispatcher we now call deleteWebhook(drop_pending_updates=true) and await
success. If clearing fails, polling does not start and a fixed error is returned.
This is a deliberate fresh-start policy: ALL pending update types (including
moderation events, joins and callbacks) are discarded, not just commands. Updates
arriving after the clear remain eligible. It runs once per process startup, not
on every polling reconnect; it does not promise replay suppression during a
network interruption in an otherwise running process. Restarting frequently can
lose legitimate queued events. Keep one bot consumer. No production call was made
from this workspace; deployment applies this policy on the next startup.

Restored classic /ping, /alive, /aalive image + uptime/RAM/CPU/disk card as requested,
superseding the earlier lightweight text-only change. PING_IMG_URL is used again.
Photo upload/file-ID caching and text fallback are reused. Resource scans now run
in spawn_blocking, not on the async worker thread; they still cost time/resources.
The card labels timing as message delivery including image, and callback latency
as not measured rather than duplicating the timing. Resource percentages are
explicitly host-visible/instantaneous CPU estimates, not bot-specific allocation.
No promise of faster ping/network. Errors still do not invent a measurement;
failed result edits still attempt a separate text result.

One new startup static contract and two changed classic-ping contracts observed
RED before implementation, then PASS. The old text-only checks were intentionally
replaced to follow the requested behavior change, not to hide a failure. All 38
offline tests pass; native translation assertions updated for 12 placeholders.
Shell syntax and diff checks pass. Rust build/tests, pending-update deletion,
Telegram backlog behavior and live classic image delivery are NOT RUN locally.

## Native PR validation and locked builds

The PR previously ran offline Python contracts only; the inherited native release
workflow ran on main/manual dispatch, leaving branch Rust changes uncompiled.
Added a native-rust job to push/PR checks: install the existing native build stack,
run cargo test --locked --features voice-native in normal-emoji and explicit
premium modes, then cargo build --locked --release --features voice-native.
No ignored/live-credential tests, stubbed native dependencies, secrets, automatic
release or deployment. Failures are not ignored; job has a 35-minute cap and uses
read-only repository permission. Runner package/network availability remains an
external dependency. Existing release and Docker builds now also enforce Cargo.lock.
No crate upgrade or feature disabling was used to make tests pass.

Two native-CI contract cases observed RED then PASS. 40 local Python checks pass;
startup helper syntax and diff checks pass. Local Cargo/Docker are unavailable.
Remote native job outcome must be inspected separately; configuring a job is not
proof of successful native compilation/testing, and even successful tests are
not a live Telegram/playback/Mongo integration acceptance. These steps do not
make required branch protection settings automatically.

## Default blockquote HTML layout

Shared rich-message text/photo sends and edits now apply blockquote layout before
Telegram length truncation, including short messages. This wraps already escaped
HTML without flattening headings, links, emoji or inline code. Existing quote
cards (including expandable/uppercase quote tags) and preformatted blocks remain
unchanged, avoiding nested Telegram blockquotes and damaged code/log layouts.
Empty content remains empty. This is a presentation helper, not an HTML sanitizer;
callers must still escape untrusted data. Button payloads/permissions and original
Start/player images, classic /ping and offline-update policy are unchanged.

Coverage is the shared rich client only. Direct Teloxide responses not routed
through it are not universally rewritten, so this is not a literal every-message
claim. Existing quote cards with extra text outside remain as authored rather
than becoming nested. Existing messages require a new send/edit to change style.
No native heading/table widget or additional Python runtime is introduced.

Two static blockquote contracts observed RED then PASS. 42 offline checks pass;
shell syntax/diff checks pass. Native tests added for idempotence, ordinary rich
HTML, escaped text, existing/expandable/uppercase quotes and preformatted/empty
content; short-message truncation expectation updated intentionally. Current
revision native compilation/rendering and Telegram visual acceptance are not yet
verified. See GitHub Actions for actual native test/build status, not these static
contracts. No live production settings were changed.

## Bounded UI-image downloads

Remote banner fallback, bot-avatar download and album-art fetch now share a
streaming response reader. It rejects non-success statuses and declared oversized
bodies, checks every received chunk before appending, and stops accumulating
at the limit even without Content-Length. Photo fallback keeps its 10MiB ceiling;
avatar and player artwork use 5MiB. Existing HTTP timeouts, image/text fallbacks,
caption style and callbacks are unchanged. Removed redundant full-buffer checks
and an extra Vec copy. Errors are fixed messages without URLs or credentials.

This bounds the accumulated download Vec only. Transport chunks/TLS buffers,
concurrent requests and decoded image memory are not bounded by it; the existing
thumbnail dimension filter still runs after decode. It is not an SSRF/redirect
policy change, complete image decompression defense, global memory quota or
performance benchmark. Embedded local banners do not use HTTP and are unaffected.

Two image-limit static contracts observed RED then PASS. 44 local Python checks
pass, shell syntax/diff checks pass. Three native real-loopback test functions
cover exact/empty bodies, declared and chunked oversize, HTTP failure and truncated
body; added but NOT RUN locally. Native CI for the earlier 6e442ff revision has
completed both emoji-mode test steps successfully; release build was still in
progress at inspection. That evidence does not verify these new changes or live
Telegram uploads. Current revision native/live results must be checked separately.

## Native Telegram rich startup and refreshed public welcome

This supersedes the earlier statement that rich messages were only imitated with
HTML fallback. Official Telegram Bot API Client.cpp at
5df614c91dab8662cfbb24a501ec89949fdcfebb registers sendRichMessage and parses
rich_message.html (get_input_rich_message); it also serializes rich table cells
and expandable_blockquote. The official website/changelog fetch still returned
403, so source—not a third-party version claim—was used to validate the endpoint.
Reference: https://github.com/tdlib/telegram-bot-api/blob/5df614c91dab8662cfbb24a501ec89949fdcfebb/telegram-bot-api/Client.cpp

Startup activity now attempts that actual native endpoint with h2 + table HTML,
not parse_mode HTML. Dynamic values are escaped. It falls back to ordinary
expandable HTML only for explicit ok=false/error_code400 or404 rejection. Network,
unreadable response, missing message ID, 403/429/5xx or outer 8-second startup timeout do
not trigger another send: delivery can be ambiguous and duplicate logs are worse.
A successful API response does not prove every recipient client renders the card
natively; client compatibility remains a live gate. No Python SDK/widget runtime
or custom Bot API server was installed. No arbitrary HTML endpoint was enabled.

Both representations use one facts list: real bot ID/name/username from get_me,
configured owner IDs (log destination only), OS/architecture from the compiled
runtime, application package version, native-feature compile state, assistant
manager healthy/total counts, tracked call count and requested emoji mode. Healthy
manager flags are not new Telegram authorization/connection probes. It reports
playback as not checked, never hard-codes Python/PyTgCalls versions, Premium UI
eligibility, audio success or voice-chat connectivity. A poisoned identity lock
skips the card instead of inventing identity. Startup logging is now after pending
update clearing succeeds and before polling starts; it still requires LOGGER_ID
and /logger enable. No private owner data was added to public /start.

Public private-chat /start retains the banner/keyboard and now uses a localized
heading plus expandable feature block across seven languages. This is photo
caption HTML, not a native rich table (sendPhoto captions are a different API).
No duplicate welcome text/image pair is sent. Help deep links retain their own UI.

Three startup-wiring cases and one native-transport case observed RED then PASS;
48 local Python tests pass. Added native tests for factual/escaped startup fields,
actual h2/table versus fallback, and real loopback sendRichMessage request order,
confirmed rejection fallback and ambiguous/permission failures without duplicate
sends. They are NOT RUN locally because Cargo is unavailable. Earlier d912643
remote native tests (both emoji modes) AND release build completed successfully;
that evidence does not validate this revision's new native rich endpoint. Current
Telegram native rendering/rejection behavior and native CI results remain open.

Startup cards have an 8-second total budget for native attempt plus confirmed-rejection
fallback; other activity sends retain 3 seconds. Startup polling may wait for that
budget; no background retry or durable audit guarantee was introduced.

## #BotStopped lifecycle notification

Added a normal-exit stop card with the real bot name/username, wall-clock process
start captured once at entry, monotonic uptime and shutdown timestamp formatted
in fixed IST (UTC+05:30). Both native heading/table and expandable HTML versions
use escaped dynamic values. Invalid timestamps render Unavailable, not a panic.
No Python versions, clone cleanup counts or voice teardown success are invented;
clone bots are explicitly not managed by this process.

Polling now installs a Unix SIGTERM listener that requests Teloxide dispatcher
shutdown; existing Ctrl+C handling remains. Its task is aborted when dispatching
ends to avoid retaining a signal waiter. After run_bot returns Ok, main cancels
the web background server and attempts the stop activity card, subject to existing
LOGGER_ID/enabled/self-event policy, once with an 8-second lifecycle send budget.
Early startup errors returning Err do not generate a false normal-stop card.
No retries on unknown delivery. A listener ending normally is reported as polling
ended, not as evidence of successful resource cleanup.

This is best-effort graceful-shutdown notification only, not an audit/outbox,
complete assistant/session cleanup implementation or SIGKILL/crash hook. SIGTERM
during very early startup, active-handler draining, network loss or host timeout
may prevent dispatch completion or log delivery. No claim of native voice teardown,
clone deletion or full health readiness fencing was added. The timestamp denotes
notification preparation after dispatcher exit, not verified OS process death.

Three new static contracts observed RED then PASS; 51 local Python checks pass.
Native timestamp/card assertions cover IST conversion, invalid timestamp handling,
escaped names, identity, uptime and absence of fabricated clone counts, but these
new native tests and actual SIGTERM/Ctrl+C/delivery flows are NOT RUN locally.
Earlier a64f0b3 remote native tests/release build completed successfully; current
revision needs its own CI and live acceptance. Shell syntax/diff checks pass.

## Shutdown-aware HTTP health and private metrics

WebState now carries the same CancellationToken used by main's HTTP shutdown.
/health responds 200/ok=true/lifecycle=running while that token is active; when
cancelled, requests reaching the handler receive 503/ok=false/lifecycle=stopping.
This remains a process-lifecycle signal, not proof of Mongo/assistant/playback
readiness. Normal server draining can close the listener instead of returning a
503 to a new connection; clients must treat connection failure as unavailable too.

Shared response middleware adds Cache-Control:no-store and X-Content-Type-Options:
nosniff to root/health/metrics responses, including route errors. Metrics retains
its disabled-by-default METRICS_TOKEN header check before any scan. Authorized
sysinfo work is moved to spawn_blocking with pre/post cancellation checks, fixed
503 failures and no result caching. A running blocking scan cannot be cancelled
mid-call, and concurrent authorized scans are not globally capped. Shutdown time
can still include draining/handler work. No auth change or performance benchmark
is claimed. Classic /ping, native activity cards and UI images are unchanged.

Two static health contracts observed RED then PASS. 53 local offline Python tests
pass; shell syntax/diff checks pass. Native real-loopback HTTP test added for
running/stopping status, headers and unauthorized metrics; existing health test
updated for new state. Native tests/build for this revision are not run locally
(Cargo unavailable). Earlier 339e691 remote native CI completed successfully;
it does not verify these changes. Actual deployment draining and authorized
metrics/network-failure integration remain live acceptance gates.

## Fiona-style optional Python health server

Reviewed Fiona keep_alive.py and music/AoiMusic/core/keep_alive.py at
3a56002f9ed74d209c5ea2e1a4008b29c848a410. The root file is a shim for an actual
threaded health server. Independently implemented its API style in our existing
tool: start_server, beat, set_ready, stop_server. No Fiona source was copied;
its selftest dashboard/watchdog/self-ping internals are not claimed as included.
This supersedes the previous one-shot-only scope.

Default execution still performs the bounded one-shot Rust probe. Opt-in --serve
starts a separate threaded server on KEEP_ALIVE_PORT (8081 default), polls the
selected Rust HEALTH_URL/loopback:$PORT every 30 seconds, and sets readiness from
successful process-health responses. Failures clear readiness on the next poll;
blocked monitoring eventually makes the heartbeat stale. Direct loopback self-
targeting is rejected. SIGTERM/Ctrl+C close the monitor. No automatic public
self-ping, anti-sleep promise or production startup change is introduced.

Imported API begins not-ready: readiness flag, fresh monotonic heartbeat (max_age
120 seconds by default) and no false component are required for /health,/ready,/.
/live,/ping are liveness-only. The runtime marker is python-health-sidecar with
playback_verified=false, preventing the Rust probe from accepting sidecar health
as Rust success. Responses have no-store/nosniff; unknown paths return JSON404;
HEAD has no body. Component names must be short public strings and values bools;
callers must never supply credentials/private data. Repeated starts reuse the
running instance; stop is idempotent and allows a fresh not-ready restart.

The Rust image, dependencies, Axum server, Render entrypoint and health path are
unchanged. This optional Python tool is not copied into or run by that image;
use a Python-equipped operator machine/separate environment if wanted. On Render,
prefer the existing Rust /health endpoint. This stdlib threaded server is not a
hardened/rate-limited public gateway. It does not verify audio, database or native
voice readiness and cannot guarantee free-host uptime.

Four new real HTTP API tests observed missing methods RED before implementation.
Seven new tests pass: liveness/readiness, unhealthy components and controlled
stale heartbeat/recovery, headers/unknown path, restart, invalid input, real
loopback Rust-probe bridging, and actual CLI subprocess SIGTERM exit. All 60 local
Python tests pass; startup shell syntax/diff checks pass. Earlier 44fbb99 native
CI passed; no Rust source changes here. External Render behavior is NOT RUN.

## Premium music banner refresh

Replaced only the three bundled Start/Help/Stats PNG assets with original
AI-generated artwork: chrome vinyl welcome, glass headphone help and glass
sound-column stats. Consistent midnight/mint/violet identity, large readable
headings and no fabricated statistics/status labels. All three previews visually
reviewed. Existing embedding, custom image URL selection, captions, keyboards,
small-caps Add me label and Fiona player renderer are unchanged. No animation,
new runtime dependency or deployment configuration change.

Existing asset acceptance tests retained: PNG signatures, Telegram photo size
and aspect constraints, embedding and configured selection. All 60 local Python
checks passed; diff whitespace check passed. This is an asset-only runtime change;
no new source behavior requiring a new RED test was introduced. Actual Telegram
rendering/compression on mobile remains unverified. The PNGs are roughly 2.3–2.5MiB
each, below the existing 10MiB photo bound; current file-ID caching is retained.

## Integrated Fiona-style keep-alive

Wired a single native Rust self-ping task into main, not a second Python server.
Follows reviewed Fiona behavior: auto-enable for RENDER_EXTERNAL_URL or explicit
KEEP_ALIVE_PING_URL unless KEEP_ALIVE_SELF_PING disables it; 25s startup delay,
300s between requests, 10s request timeout, /live or /ping target. No new runtime
dependencies. Axum exposes those lifecycle aliases using existing health handler
and no-store headers; they are not authenticated playback/DB readiness checks.
No fabricated heartbeat/readiness integration with Telegram handlers was added.

No redirects or credential/query/fragment URLs; invalid config logs a fixed warning
and disables the optional task rather than failing bot startup. Response bodies
are not accumulated; only 2xx is successful. Failure/recovery logged on transitions
without URL/raw errors. Cancellation interrupts startup sleep, in-flight request,
and interval sleep; main joins the task during shutdown. No restart/re-auth loop,
force uptime, provider sleep circumvention or Python runtime installation claim.
This supersedes earlier optional-Python-only self-ping integration limits.

Two static integration contracts RED then PASS; 62 local Python checks pass.
Added native config tests and real-loopback HTTP failure/recovery/cancelled-delay
test. Native new tests/build not run locally (no Cargo); CI and actual Render
ping/termination remain acceptance gates. Actual host termination still emits
best-effort #BotStopped and cannot be prevented by a liveness task.

## Bounded self-ping timing controls

Added Fiona-named interval/timeout/start-delay environment settings to the native
runtime. Defaults remain 300/10/25 seconds. Bounds are 30–3600/1–30/0–300;
invalid, negative and overflowing values use defaults; valid extremes clamp.
Connect and total request timeouts use the resolved timeout. Startup logs resolved
numeric timings only, never target URL. No new dependency or more aggressive
retry behavior. Existing cancellation and single sequential probe task retained.

New static configuration contract observed RED then PASS; 63 local Python tests
pass. Updated earlier static literal-timeout assertion to bounded setting contract
because timeout is now configurable. Added native boundary-value tests and actual
loopback hung-server cancellation test (accept connection, never send a response,
cancel and require task exit within two seconds). Native new tests/build and live
Render lifecycle remain unverified locally; CI must validate this revision.

## Forty additional starter language packs

Added 40 UTF-8 locale YAML files (47 total selectable languages), discovered by
the existing loader and language keyboard. Each has 13 translated core fields:
native display name, welcome headline/body, Add me, Commands, Language, Back,
Close and five language-flow messages. One additional explicitly English resource
card preserves classic ping placeholders; other missing fields use existing
English fallback. Commands/aliases/help module bodies are not newly translated.
No authorization/persistence changes, fabricated full-coverage claims or remote
translation service. RTL scripts included but actual Telegram bidi layout requires
live acceptance. No production data or external credentials used.

Catalogue generation data is reproducible via scripts/add_locale_catalogue.py.
Initial translations require native-speaker review. Core locale/placeholder test
observed RED then PASS; 64 local Python checks pass. Added native serde YAML parse
checks for all 40 packs, 47-locale discovery and missing-key English fallback;
native tests/build not run locally. Existing seven packs, banners, Add me English
small caps and keep-alive remain unchanged. Existing selector has 47 language
buttons plus navigation, below Telegram's 100-button maximum. Actual language
selection/persistence and RTL rendering on a live bot remain unverified here.

## First full-message translation expansion (remaining work explicit)

Expanded 17/40 new languages using 5,826 translated strings from Fiona pinned
3a56002f9ed74d209c5ea2e1a4008b29c848a410 music/strings/langs under the retained
Fiona-AoiMusic MIT license. This adds real general, playback, queue, admin, auth,
playlist, broadcast and error responses, not copies of the English catalogue.
Existing translated navigation wins; keys absent from our English catalogue,
unchanged English strings and mismatched numbered placeholder sets are skipped.
Display branding adapted while functional URLs/placeholders remain unchanged.
No upstream code executed. No credentials or production data sent to translation
services. Imported strings retain upstream HTML/emoji syntax; tag vocabulary was
inspected. No claim of complete HTML delivery or linguistic quality verification.

TRANSLATIONS.json records immutable upstream paths/SHA256, imported keys and exact
missing keys per expanded locale. Each has 350–361 fields of 1,081 English fields;
23 new packs still have starter coverage. Full 40-language translation including
new Rust-specific messages and helpers is NOT DONE. Missing keys still resolve
through existing English fallback. No alias changes or copied-English completion.
Starter generator now refuses to overwrite existing locale files, preserving
later work. Importer preserves existing translations and its report on rerun.
Optional import tooling needs PyYAML/gh; runtime/CI tests need no new dependency.

Expansion contract observed RED then PASS: requires over 100 fields for each
expanded pack and matching numbered-placeholder identity against English JSON
lines. Existing native locale parse assertion changed from exactly 14 entries to
at least 14, as expanded translations intentionally add fields; all other native
checks remain. 65 local Python tests pass; diff check passes. Native CI and actual
Telegram language rendering are not verified for this expansion; no live-test
substitution or full-completion claim.

## Second translation batch: help catalogues

Imported 153 translated helper templates (9 categories × 17 expanded languages)
from the same pinned MIT Fiona source. No new aliases or parser behavior. Existing
runtime English-first command aliases remain stable. Import checks exact numbered
placeholder identity against English and retains local entries. Source paths,
SHA256, keys, missing keys and placeholder lists are recorded in TRANSLATIONS.json;
import rerun preserves that report alongside prior language coverage metadata.

Seven help categories use these templates through existing formatter. Play and
P-List intentionally use corrected help_play_body/help_plist_body strings, not
legacy helper templates, because their upstream command mappings are wrong.
Those corrected bodies, appended extra help and management help remain English
fallback where untranslated. All 153 source templates are retained, but only
119 (7×17) are newly reachable via current help rendering. This is not full
40-language completion. Native-speaker/Telegram rendering review still pending.

New helper contract observed RED then PASS. 66 Python offline tests pass, including
placeholder manifests and over-100-fields expansion checks. Added native serde
parse/loader assertions for all 153 helper entries; native tests not run locally.
No runtime dependencies or permissions/persistence changes; existing licenses
retained. Live bot tests and current CI are not claimed as completed.

## Third translation batch: corrected Play and Playlist help

Independently drafted help_play_body and help_plist_body in all 17 expanded
languages (34 additional messages). These are the actual runtime-selected bodies,
not the legacy Fiona helper templates. Retained {0}..{3} and {0}..{1} respectively,
literal command aliases, force-play immediate track interruption warning, channel
linking, stream URL behavior, autoplay, instant streaming, radio and saved audio/
video playlist distinctions. Argument syntax tokens remain command identifiers.
No alias registry or behavior changes. Appended extra and management help still
fall back to English; remaining 23 starter packs unchanged. Not full completion.

Added deterministic generator scripts/translate_corrected_help.py with initial
translations explicitly flagged for native-speaker review. No remote translation
API or credentials used. TRANSLATIONS.json records localDrafts separately from
upstream imports, removes these fields from missing lists and updates counts.
The pinned importer now preserves that local-draft attribution on rerun instead
of discarding it; existing translated fields remain protected by merge policy.

New core-help contract observed RED then PASS. 67 local Python tests pass,
including numbered placeholder sets, all functional command tokens and prior
coverage/manifest tests. Added native loader tests asserting actual non-English
runtime messages and single placeholder instances; native new tests/build and
live Telegram rendering remain unverified here. No full catalogue or linguistic
review success claims. Diff whitespace check passes.

## Premium emoji default enabled (supersedes previous opt-in policy)

Per user request, absent PREMIUM_EMOJIS now selects custom emoji mode. Explicit
true/1/yes/on enables it; false/0/no/off, empty, malformed and non-Unicode values
use Unicode compatibility mode. Example env now says true. Explicit existing
false production configuration remains respected; no remote env was changed.
Shared message/keyboard renderer remains the same. This preference is not proof
of Telegram bot eligibility; no automatic eligibility detection or ambiguous-send
retry is introduced. Earlier Unicode-default statements describe historical
behavior and are superseded by this section.

Updated static default contract observed RED then PASS; native pure-setting test
covers absent, enabled, disabled, whitespace and malformed values without unsafe
global environment mutation. All 67 local Python tests pass. Native tests and
live custom-emoji acceptance remain unverified for this revision.

## Fiona supplemental premium emoji integration

Imported four data-only JSON packs from pinned Fiona commit
3a56002f9ed74d209c5ea2e1a4008b29c848a410: Summon60, Rijif200, News100, Nyxa25
(385 source pairs, including duplicate glyphs). assets/emoji/UPSTREAM.json records
upstream paths/hashes/license. Retained MIT attribution. Later packs override
matching normalized Unicode glyphs, as Fiona does. Original 150 named IDs remain
in their registry; shared pe()/button semantic lookups prefer matching pack IDs.
No upstream Python code executed or new runtime dependency. Raw source data
retains every pair, but runtime direct-glyph lookup uses newest preferred mapping.

Added shared HTML text promotion before caption/message truncation; attributes,
existing tg-emoji blocks, code/pre and unknown composed glyph sequences are left
unchanged. Known glyphs use Fiona IDs with visible Unicode fallback. Idempotent
promotion avoids nesting tags; disabled mode preserves existing compatibility
normalization. This isn't a sanitizer or universal emoji/grapheme engine. Direct
Teloxide sends, native rich table HTML and generated image lettering remain
outside scope. No retroactive edits, premium-eligibility detection or speculative
send retries. More HTML markup can consume the existing conservative raw-caption
length budget and shorten visible text; Telegram's actual custom-emoji limits may
also reject dense content. No claim that every glyph/send path is converted.

Pack/wiring contract observed RED then PASS. Existing quote-order static assertion
now checks normalized→promoted→blockquote→limit order. Native serialization
expected IDs updated to pinned Fiona pause/close IDs, keeping other action/style
checks. Added native promotion tests for literal pack ID, idempotence, attributes
including quoted >, code/pre, existing custom tags and Unicode recovery. All 68
Python offline tests pass; new native tests/build and live Telegram eligibility/
rendering remain unverified locally. No deployment secret/config changes.

## Eldian comparison-driven message acknowledgement hardening

Reviewed Kafka/Nobara pinned source and EldianXMusic repository metadata; see
COMPARISON.md for exact files, revisions and limits. No reference code copied.
Fixed our shared sendMessage acceptance: checked positive i32 ID is required,
with no bookkeeping or internal retry on unknown/malformed acknowledgement.
Shared post_json drops raw response descriptions from errors and retains only
method/numeric error code. Caller-level retries/fallbacks and multipart/photo
error paths remain separate review scope. No claim of global no-duplicate sends.

Two new static cases observed RED then PASS. Added native loopback tests for
missing/zero/negative/overflow/string IDs, confirmed success/bookkeeping and raw
API-description non-disclosure. 70 local Python checks pass; native current
build/tests and live acceptance remain unverified. Prior native CI failure
observed but logs inaccessible due outbound results-host restriction; exact
failure cause unknown, not assumed fixed by this increment. Diff check passes.

## Guardian opt-in media/edit defender

Implemented native module, not docs-only: command interception for / and .,
normal-message media scheduling, edited-message scheduling and a dispatcher-owned
Mongo worker. New private collections guardian_settings/guardian_jobs use compound
bot+chat identity; message jobs additionally include ID, type and settings revision.
Mongo _id uniqueness plus $setOnInsert deduplicate observed updates; due worker
find_one_and_update atomically claims pending jobs and scopes every scan by bot.
No raw content, filenames or user names stored in jobs/permits. Added due index.
No legacy collection/schema renamed. Settings/permits persist; no memory-only fallback.

Bot owner or fresh getChatMember owner/admin with BOTH restrict+promote rights may
use every Guardian command. Sudo/auth/approved are not alternative permissions;
anonymous sender_chat commands and channel identities denied. Reply-only permits
are per chat, capped at100 IDs; list is numeric IDs, never injected user HTML.
Default off; timers 60..21600 seconds with explicit units/off and checked overflow.
Edit-only/media-only setters disable the opposite timer. /guard does not invent a
timer. Both current bot delete permission and latest durable settings/revision/
permit state are checked before deletion. Exempt users are only explicit Guardian
permits; this bot's own messages are not scheduled. Other existing moderation may
still delete immediately, including anti-edit; permit is not a universal bypass.

Bounded 256 striped per-chat locks serialize config/schedule/delete within the
supported single consumer. Each configuration/permit mutation increments revision,
conservatively cancelling ALL prior pending jobs in that chat, not only a target
user's. New updates use a new job identity after a revision. Repeated edits in one
revision do not reset the first deadline. Worker starts after dispatcher setup and
stops/joins when polling ends; cancellation may interrupt an in-flight request,
leaving its job claimed. One process per bot remains required: this is NOT a full
multi-instance fencing protocol. Do not operate independent configuration writers.

At-most-once attempts, NOT guaranteed deletion: claimed jobs are never automatically
reclaimed. Crash after claim, permissions loss, rate limits, database failure or
ambiguous Telegram response may leave a claimed/failed/cancelled job and an undeleted
message. Pending jobs recover after restart; configured update backlog dropping
still intentionally loses unseen updates. Deadline is server observation time,
not original sent/edit time. 20 due jobs/pass plus2s pause; no exact-time guarantee.
Success removes same-message jobs only after Telegram acknowledgement. Failed/
claimed/cancelled records have no TTL/automatic retention cleanup yet; operators
must monitor collection growth. No raw API errors logged; fixed failure warnings.

Added English Guardian help category (other locales fall back) without changing
existing buttons/banners. Strict timer/authority/scope/permit/revision tests and
message-parser/media-shape native tests included. Native isolated real-Mongo test
is explicitly ignored until GUARDIAN_TEST_MONGO_URI is provided; it checks atomic
concurrent claims, cross-bot isolation and non-reclaim after worker restart, using
only a fresh unique guardian_test_* database. No mocked success claimed. Two static
wiring/persistence contracts observed RED then PASS. 73 local Python checks pass;
native build/tests, real Mongo integration and Telegram authorization/deletion/
recovery acceptance NOT RUN locally. Production enablement remains gated on those
checks, including revoked rights, crashes, network ambiguity and existing rules.

The offline/native CI workflow now provisions an isolated Mongo7 service and
explicitly runs the ignored real-Mongo Guardian test after native mode tests.
Mongo binds only runner loopback; no production URI is used. This CI integration
contract also observed RED then PASS. The CI invocation has not yet completed;
it is evidence of test wiring, not evidence of passing Mongo behavior. Earlier
native failures can prevent this step from running until resolved.

## Streaming caption/button polish and Fiona base emoji list

Fiona comparison in COMPARISON.md records inspected source and concrete differences.
All main player button states now carry explicit style (Autoplay OFF no longer
unstyled); destructive red/positive green/primary blue hierarchy retained. No
callback changes or image replacement. Caption heading precedes metadata quote,
title bound increased48→72 scalars, duration and existing localized media-type
label combined. Requester name remains escaped/bounded; ID0 switches icon only.

Imported147 initial literal emoji pairs from pinned Fiona custom_emoji_pack.py via
AST literal extraction, not source execution.85 normalized glyph mappings extend
supplemental coverage; newest supplemental overrides retained. Immutable source
and derived hashes/license recorded. Original150 semantic registry retained.

Two initial static polish contracts RED then PASS; added base-hash contract.76
Python offline checks pass. Added native caption escaping/heading/title preservation
and every player pause/autoplay state style assertions plus a pinned base emoji ID
check. Native CI/tests and real Telegram caption/colors/emoji rendering for this
revision remain unverified; earlier native failures remain a merge blocker until
resolved. No claims of bot eligibility, playback correctness or broader localization.

## @all routing and direct moderation emoji rendering

Removed @all from the admin-report trigger; it already parsed as command all and
was reaching tag-all after first emitting a report. New pure report helper excludes
all-command input, including @all with @admin in its custom text. Other-bot mentions
still pass through existing command address filtering. @admin/@admins retain
report semantics. No relaxation of tag-all admin/moderator permission, disabled
command policy, member enumeration or canceltag behavior. Bot API fallback cannot
list everyone; assistant availability remains necessary for full enumeration.

Direct report content, shared manage::say replies and tag-all batches now call
existing truncate_html, applying normalization/premium promotion/blockquote and
length bounds instead of bypassing rich formatting. tg:// mention attributes and
existing custom wrappers are preserved. This does not convert all direct sends,
unknown emoji or images. Native fixed-ID checks cover 📣 and 🔔 plus Unicode mode.
Existing tag worker sessions/retry/error reporting are unchanged; no claim of
fully reliable delivery or duplicate-session prevention.

Two static routing/format contracts observed RED then PASS. Added native routing
cases for bare/argument/newline @all and @admin separation.78 Python checks pass;
native build/tests and live Telegram mention/emoji rendering remain unverified.
Earlier unresolved native CI failures remain a merge/deployment gate.

## Native CI failure diagnosis and regression repair

Added failure-only bounded cargo log tail annotations because external Actions
blob/results logs are blocked from this workspace. Pipefail preserves cargo
failure, tee retains a runner-local log, workflow annotations escape control
characters and bound size after expansion. Diagnostic tests observed RED then
PASS. No deployed credentials are used by these CI tests; no environment dumps.

Observed actual native failures via Checks API, not guessed: Guardian video test
fixture was not recognized, help-grid count still expected12 instead of13 after
adding Guardian, and fallback test incorrectly expected English for the now-
translated Bengali general_1. Repaired wire media fixtures with explicit metadata,
updated category count while asserting Guardian present, and tested fallback via
an actually absent key while verifying present translated general_1 normalization.
No media type or fallback requirement removed. All107 library tests passed in
native Unicode mode at08ce773 (one real-Mongo test ignored in ordinary invocation).

CI then exposed command inventory not scanning guardian.rs: added actual module
to scan rather than exempting /guard or /unpermit. Both native modes, explicit
real-Mongo test and locked release remain gated on the following CI run; success
is not inferred from library tests alone. Local80 Python tests pass, shell syntax
and diff checks pass. Actual Telegram live auth/playback/deletion remains untested.

Further CI gates exposed original-six-language key parity missing the new Guardian
help key, and the offline pipeline's premium assertion still using the old music-
note ID. Added real Guardian help translations in ar/as/ckb/hi/my/tr, preserving
the strict parity tests (no English-copy workaround or exclusions). Added local
mirrors of core-pack key/placeholder/emoji parity. Updated the exact premium notes
ID assertion to pinned Fiona5039771357349413873; Unicode/no-fake-voice assertions
remain.82 local Python checks pass. Both native library emoji modes have passed
on remote runs; latest full integration/Mongo/release outcome remains pending at
this point. These edits repair tests/translation omissions, not proof of live
Telegram playback or production moderation readiness.

### Final remote verification for this repair

GitHub Actions run50619411652 at427cfced21fb08d4e7dc7982b43f91a35f78b7f9
completed SUCCESS. Confirmed through jobs/step results: full native suite with
PREMIUM_EMOJIS=false, full suite with true, explicit Guardian isolated REAL Mongo7
atomic-claim test, locked voice-native release build and offline contracts. The
ordinary native test invocations retain ignored production Mongo/media API tests;
the isolated Guardian Mongo test is run separately, not mocked or inferred.
Earlier pending/failure notes above are historical and superseded for this source.
Final documentation-only follow-up does not alter the tested Rust source.
82 local Python checks, bash syntax and diff whitespace checks pass. Actual live
Telegram authorization, media playback, delivery/emoji appearance and Guardian
production deletion remain NOT RUN; CI is not deployment or live proof.

## Aoi comparison follow-up: tagging ownership, status and richer moderation UI

Verified fetched active branch files all196 byte-identical to origin/arena branch
before restoring stale local Git/index metadata (soft reset + read-tree only).
No working-file contents removed. Re-read current pinned Aoi main0f1a1306;
COMPARISON.md records specific reference files and truthful feature gaps.

New native tag-session registry replaces shared DB tagging boolean. Atomic entry
claim rejects duplicate starts; identity-checked RAII release covers preparation
failure, completion and task panic/abort. Cancel marks the current token but keeps
ownership until the running task exits, preventing old-task/new-task flag races.
No sessions or member lists are resumed from old DB flags after restart. Adds
/tagstatus (same moderator gate), total/confirmed/cancel-pending status, ID dedup,
per-batch permission recheck, positive message ID acknowledgement counting and
failure-stop without retry. Cancellation wakes inter-batch wait, not an API call
already sent. Notice of ended session distinguishes unconfirmed/stopped outcomes.
If rich text truncation loses any intended member link, compact numeric-ID links
replace the verbose batch. Posted mention != guaranteed Telegram notification.
Assistant/full-member enumeration limits and1000-member fetch cap remain; no new
claim of complete membership, multi-instance coordination or graceful task drain.
Progress/duplicate/completion messages initially English; source7 help updated.

Extended existing premium formatting to saved photo/video/animation/document/
audio/voice note captions and explicit report output, preserving parse mode and
Unicode override. No arbitrary ID replacement, no retrofit of images/native
widgets/unknown/direct paths. Kept Fiona artwork and current music controls.

Two static contracts observed RED then PASS. Added native ownership/cancel/restart/
cross-chat/concurrent-start tests plus overlong-batch mention retention test.
84 local Python checks pass after provenance updates; native current CI/build and
live Telegram permissions/cancel/deletion/playback remain unverified at this stage.
Previous427cfce native both-mode tests, real-Mongo test and release success are
historical evidence only, not certification of this increment.

## Tag-all completion lifecycle follow-up

The completed worker now releases its session lease before the best-effort final
Telegram notice. A stalled or failed notice can no longer block a new tagging
session; final progress is an owned snapshot, not a live registry reference.
The last acknowledged batch also skips the unnecessary two-second throttle wait.
Cancellation during an in-flight batch still retains ownership until that call
returns: this change does not loosen that safety rule. Added native abort, panic,
cross-chat isolation and completion-snapshot/restart tests. The wiring regression
check was observed RED before the fix and PASS afterward. Live Telegram remains
outside this offline acceptance; sessions remain process-local.

## Cross-command improvement pass: management, music and tools

Shared localized-template rendering now scans the template once rather than
replacing inside previously inserted arguments. Titles, user names, moderation
reasons and other arguments containing `{1}` or `{}` stay literal. Indexed and
sequential placeholders remain supported, missing arguments remain visible, and
Unicode arguments are retained. This benefits management, owner, music and tools
callers without changing their authorization or trusting unescaped HTML input.
Callers must still HTML-escape untrusted arguments where appropriate.

Music `/seek` and `/seekback` no longer panic on i64::MIN. Existing ten-second
fallback and command-controlled direction are retained. Queue seek arithmetic
handles the full unsigned position range, negative deltas and integer extrema
without wrapping; periodic playback ticks saturate too. Tests cover bounded and
unknown-duration tracks, paused ticks, absent chats and tenant isolation. This
is arithmetic correctness, not a claim of transactional voice acknowledgements:
queue/voice seek rollback and callback acknowledgement consistency need further work.

Tool audio/video downloads now attach escaped, bounded HTML captions through the
shared emoji/Unicode formatter. Audio title metadata remains unchanged. Size
limits and temporary-file cleanup are preserved. No change to media sourcing,
download permissions or Telegram eligibility is implied.

Four local regression wiring checks were observed failing before fixes and
passing afterward. Native behavioral cases cover literal template arguments and
integer-boundary position handling. Live Telegram download/seek/render acceptance
has not been run. Broader management/music/tools review continues; this is not an
assertion that all commands, translations or direct message paths are complete.

## Responsiveness: remaining inline host-resource probes

Moved `/speedtest`, privileged stats callbacks and owner `/usage` host scans to
Tokio's blocking pool through `collect_snapshot_async`. `/ping` and web metrics
already offloaded these scans. This prevents these procfs/disk scans from occupying
an async worker; it does not claim a measured Telegram latency improvement or fix
remote image/Telegram timeouts. Join failure is logged without fabricated stats.
Two source regression checks observed RED then PASS; native test executes the
async scan on a current-thread runtime and checks real host metric validity.

Cbgram (abhiadi23/cbgram) and Wzgram (rjriajul/wzgram) repository metadata identifies
Python and LGPL-3.0. They are not drop-in replacements for this Rust Teloxide /
Ferogram deployment. No code/dependency imported and no performance superiority
inferred from project descriptions. A transport rewrite is not justified by one
20.6-second image-inclusive probe; live stage timings are still required.

## Antiflood feature completion

Added admin-only `/setfloodtimer`, `/floodmode`, `/clearflood` and restricted `/flood`
settings inspection to the existing management permission gate. `/setfloodmode`
remains an alias; dot prefix now routes through the shared command parser.
`/setflood 7` configures consecutive eligible messages; another sender (including
an exempt sender) interrupts that run. `/setfloodtimer 10 30s` counts each user's
messages in a half-open sliding window. Either detector can trigger. `/setflood
no|off` disables both; `/setfloodtimer off` disables only the timer. Counts2–100,
windows1s–1h; tban/tmute require explicit1m–365d duration, strictly validated,
not clamped into Telegram's accidental-permanent range. New configs default to
delete; legacy fixed10s settings/mute default remain active until an explicit save.

Actions ban/mute/kick/tban/tmute/delete use acknowledged Bot API operations.
Kick unbans only after a confirmed ban; false/error/uncertain replies do not earn
success notices or retries. Clearflood deletes only recorded messages belonging
to the triggering user; cleanup errors are logged separately, not called success.
It cannot recover messages predating a restart, removed counters or bot visibility.

New configuration is one Mongo document per chat with deterministic unique _id;
cache publishes after acknowledged persistence, with explicit failure reply.
Configuration counters reset on save/change. Existing settings hydration restores
configs on boot. Counters are atomic per-chat/process and bounded (4096 chats,
1000 active timed senders per chat,100-message thresholds); overflow drops new
tracking rather than inventing punishments. Replay/out-of-order messages ignored.
No distributed counter coordination; cached admin exemptions retain their existing
staleness limits. Earlier enforcement rules may consume a message before counting.
Multi-bot Mongo database isolation remains a deployment requirement.

Added native tests for boundaries, duplicates, other senders/chats, reset/config
change, timer expiration, exemptions, failed-save publication, temporary API expiry
and failed-kick handling; an isolated real-Mongo persistence/restart/chat-scope
test is wired into CI. Local API fixtures are not live Telegram acceptance.
Help extended in original7 locales; new operational notices remain English.

Native CI first caught a locked-Teloxide API mismatch: successful moderation
methods return `types::True`, not bool. Removed bool operators; successful
`True` deserialization is the acknowledgement, while false/malformed replies are
errors. The failed-kick fixture specifically checks that false cannot advance to
unban. This preserves the strict success boundary rather than accepting false.

## AFK presentation and optional reasons

Unified `/afk` and `brb` status messages with a shared escaped-name HTML card:
clock + linked full display name + small-cap AFK confirmation. Return message has
a separate welcome line and elapsed-time line (e.g.11s). Reason appears only when
provided; blank/absent reasons no longer turn into a synthetic "AFK" reason.
Reasons are trimmed and limited to300 Unicode characters before storage; supplied
markup is escaped, not interpreted. Reply/mention notices share the same optional
reason layout and bounded premium/Unicode output. Mention notices use linked IDs
when the target's display name is not available; no external profile lookup added.

AFK updates now preserve current state until replacement, and setting detection
uses exact parsed command names across prefixes rather than `/afk...` substring
matching. Normal group messages still clear AFK once and display elapsed time;
existing private-message clearing behavior is unchanged. Cache remains user-global
and process-local, not per-chat or Mongo durable; this pass does not change that
contract. New templates translated in original7 locales; others use English
fallback, retaining legacy translation keys intact. Static regressions observed
RED then PASS; native renderer test covers HTML-special names, literal placeholders,
no-reason and supplied-reason cases. Live Telegram appearance remains unverified.

Reapplied only AFK after the requested restore. Start presentation remains exactly
as at1cc5a5d; no management welcome or Home/navigation changes were restored.

## Start video and faster response path

User-authorized MP4 now defaults via START_VIDEO_URL to
https://files.catbox.moe/m4i9nv.mp4. Both group/private /start use sendVideo with
streaming support, existing captions/keyboards and reply context. Help deep links,
ping, help artwork and music controls are unchanged. START_VIDEO_URL=off restores
START_IMG_URL/static media. No video was downloaded or inspected in this sandbox:
Catbox is outside available network hosts, and Telegram compatibility/size remains
live acceptance. This is start-response media, not a deployment/log startup clip.

Successful positive message acknowledgement caches the video file_id in memory;
subsequent starts reuse it. Cache resets on restart and is bot-client-local.
Video caption tracking uses editMessageCaption so existing navigation works.
Exactly one video request per start, with an8s request deadline instead of a
photo URL/download/upload retry chain. Only explicit400/404 API rejection permits
text fallback; timeout/invalid JSON/missing ID/rate limit do not retry or fabricate
success, since delivery may be ambiguous. A rejected cached ID is evicted without
another video attempt in the same command. No guaranteed latency benchmark claim.

Served-user/chat writes run as best-effort background bookkeeping, not awaited
before sending the start response. These writes are not permissions or grants;
failures are logged, and process shutdown can lose pending registration. Other
command authorization and durable moderation settings are unchanged.

Two local wiring tests observed RED then PASS. Native tests cover positive ack,
cache population, caption-edit tracking, explicit rejection fallback and no retry
on unknown/malformed/rate-limited outcomes. Config test covers default and off.
This session initially had stale Git metadata; all203 tracked remote files were
verified byte-identical before restoring index/HEAD without touching contents.

## Chisa: user-selected artwork, shared start/help video

Kept selected Catbox MP4 for /start, /help and help deep links using the same
acknowledged video/file-ID-cache transport. Existing caption navigation works
through editMessageCaption. Shared Help fallback uses HELP_IMG_URL when the
video is explicitly off. Explicit400/404 video rejection falls back to text;
uncertain delivery is not retried. Group help retains its existing long-text
fallback when the response cannot fit a caption.

Mapped first supplied JPG to ping and second to stats/other static config
fallbacks. Removed only generated assets/ui/start.png,help.png,stats.png and their
embedded upload branch. Remaining builtin:* references fail explicitly rather
than access files; native regression checks this. Fiona renderer/cover artwork,
fonts, emoji assets, source attribution and functional API identifiers retained.
No external images downloaded (host outside available workspace network access),
so content/Telegram compatibility and latency remain live acceptance, not claims.

Chisa is the README/default display-name fallback; real Telegram getMe name and
username remain authoritative, with no remote account-name change attempted.
Environment overrides remain supported. Old builtin:* deployment overrides need
removal; example config and README updated. Updated obsolete banner tests to
assert deletion, supplied URLs, overrides and safe legacy-key rejection; new
media-wiring tests observed RED then PASS before provenance refresh.

## Four-column Help and incremental moderation completion

Changed Help from2×5 pagination to4×6: all22 existing categories fit in one page,
last row partial. Kept styles, callbacks, localization, Unicode mode and nav row.
Assigned category keys with distinct glyphs and added a native assertion over
resolved emoji IDs (Fiona may merge aliases). This avoids claiming uniqueness from
key names alone. Less paging is a structural round-trip reduction, not a measured
network/voice speedup. Earlier two-column notes above are historical.

Added admin-only /unwarn removing one latest warning with Mongo $pop + returned
post-update state. New command refuses offline success. Warning add/remove/reset
share per-(chat,user) async locks; unrelated users are not serialized. Add/reset
publish cache only after DB ack when connected. Lock entries last for process
lifetime; multi-instance caches remain unsynchronized, not distributed fencing.
Real-Mongo test covers concurrent removal, other users/chats, empty removal and
restart. Existing offline add/reset test mode remains for legacy unit coverage.

Plain /mute now accepts a leading strict1m–365d duration; invalid numeric-looking
tokens fail usage rather than become permanent mutes. Existing reason-only mute
remains permanent. /tmute also uses strict duration parsing (no clamping). Added
native input boundary tests. Other moderation actions/permissions unchanged.

Added /raid on|off as explicitly scoped join-request shield, not mass punishment.
Enable checks bot Invite users permission. Mongo ack precedes cache publication;
request handler checks shield before existing join-notification setting and
attempts one decline for unapproved/non-owner/non-sudo requesters. No retry or
success notice after unconfirmed decline. Off does not retroactively approve.
Direct joins, old pending requests, current members and explicit admin approval
flows are not blocked. Actor uses existing moderator gate; settings keyed by chat
within existing per-bot database deployment isolation. Added real-Mongo persistence
restart/scope/offline-failure tests and CI gate. New notices initially English;
original7 help packs extended with translations. API/live moderation not tested.

No three-page promotion-rights selector or universal full-rights grant shipped in
this increment. Existing direct promotion must not be described as those features.
Strict requester-bound, expiring callbacks plus grant-right intersection remain
required before that panel can safely ship. This is not "everything faster/done".

Native CI caught that locked Teloxide has no ChatMemberKind::can_invite_users()
convenience method. The raid bot-rights check now explicitly accepts Owner or
Administrator.can_invite_users, rejecting other kinds and lookup errors.

## AFK shortcuts, attachments and timed notice cleanup

Added /brb and .brb as public aliases, plus exact unprefixed `off [reason]` alongside
`brb [reason]`. Prefix AFK detection now honors the target bot username, so a
command addressed to another bot is not considered our status update. Preserved
styled linked-name confirmation/return and optional escaped300-character reasons.
Status is a single atomic map entry (reason,time,name,optional attachment) rather
than split maps, so replacement/return removes the associated attachment too.

Reply to supported photo/video/GIF/sticker/audio/voice/document with /afk or its
aliases to capture a Telegram file ID. Protected content and non-media replies
are excluded. Media is reused only in its source chat; cross-chat AFK status is
still visible under the existing user-global AFK model, but private attachments
are never broadcast to other groups. No new downloads or third-party URLs used.
No attachment on a replacement command clears the old attachment. Notices now
use stored display names, support caption mentions and media-only replies, dedup
recipients, and cap each incoming event at5 AFK users/attachment copies.

Mention/reply text and each successfully acknowledged attachment copy get their
own180s best-effort deletion timer from acknowledgement. Text is sent first;
failed/ambiguous attachment sends do not retry, and no deletion is scheduled for
an unknown ID. AFK confirmation/return messages and original media are not deleted.
Timers and AFK state remain process-local: restarts/crashes can leave notices;
missing delete rights/API failures are logged, not reported as cleanup success.
No durable auto-delete guarantee or live Telegram media acceptance claimed.

Native tests cover7 media types, protected/unsupported media, same/cross-chat scope,
exact/unicode/length-bounded bare triggers and virtual-time180s scheduling. Added
Tokio test-util as a dev-only feature on the existing dependency (MIT; no package
change). Existing styled-card tests retained; original7 AFK help packs updated.
Other locale packs retain old help text. Prior moderation increment native CI
50756431287 completed successfully before this AFK work; not evidence for this
new increment, which needs its own native run.

## Filters and greeting increment (no CI checking requested)

Reused existing filters collection/cache and matcher. Reply-saved filters now
store a versioned same-chat source reference plus supported URL keyboard. Sending
uses copyMessage, preserving Telegram-supported entities/custom emojis/media
without flattening text. Source must remain accessible; protected/cross-chat
sources and non-URL keyboards are rejected at save time. Unknown stored envelopes
fail without dumping serialized content or retrying an ambiguous copy. Legacy and
explicit-text filters keep plain-text behavior. This is not support for every
native rich message, callback keyboard or new button-markup syntax.

Added /unfilter alias with acknowledged DB removal. /unfilterall and existing
/removeallfilters now create styled confirm/cancel buttons. Session nonce is
random, bound to requester, origin chat/message and target, expires after120s,
and is consumed atomically after current moderator recheck. Cross-user/chat,
expired/replayed callbacks cannot delete. Removal conditions each Mongo delete on
snapshot trigger+reply; new keys/changed values survive. Cache publishes only on
ack; local per-chat locks serialize filter writes. Same-content ABA is not
versioned, multi-instance caches remain unsynchronized, partial/ambiguous errors
are explicitly reported (no retry). Confirmations are process-local and limited
to1024 pending entries /1000 filters per confirmation. Source-copy notifications
are not a durable backup; deleted original messages may stop filter replies.

Greeting named fillings now cover all10 requested fields with single-pass,
escaped substitution. Only templates requesting {count} add a member-count call.
/welcome without args shows status+text preview. Added moderator-only /botperms
and Mongo-acknowledged /cleangoodbye toggle; goodbye watcher deletes prior bot
notice best-effort and records the next acknowledged ID. Existing welcome/rules
save handlers remain text-only; media greetings, formatting-preserving rules and
buttonurl/~/:same/style/disabled syntax are explicitly deferred, not advertised.
Original7 help packs extended; new operational notices initially English.

Local source contracts observed RED then PASS. Added native unit/HTTP-fixture
cases for literal named filling, escaping, copy ack/no-retry, protected/cross-chat
capture, URL/action keyboards, confirmation binding/expiry and offline failure.
Native tests were not executed locally (no cargo); no CI checks/waits or live
Telegram tests performed, per request. This increment requires native validation
before merge and must not inherit earlier CI success claims.

## Rich activity feed increment

Reused the owner opt-in LOGGER_ID gate and rich Telegram client. Added escaped,
linked user identities; first-acknowledged Mongo registrations using deterministic
new-record IDs; independent my_chat_member add/remove routing; expandable premium
cards; queue/transport-accepted playback/failure and voice-control/release hooks.
Voice hooks sit after successful native operations, never enqueue acceptance;
weak AppState capture avoids a runtime reference cycle. Removed the existing
voice-join console message's media URL. Separate /setlog moderation delivery now
uses the same bounded background budget without changing its destination policy.

Source contracts observed RED before implementation. Added native escaping,
redaction, capacity and offline registration tests and an isolated real-Mongo
concurrency/legacy/restart test. No local cargo toolchain, native or live Telegram
execution; no CI checks/waits per instruction. Python source contracts cannot
prove compilation or remote rendering. Before merge, run native tests and the
ignored isolated Mongo fixture, then validate actual Telegram custom-emoji fallback
and voice transitions. Delivery is best-effort/no outbox; first-user coverage is
handled /start registrations, not every observed Telegram user. No audible-output
or track-correlated playback-confirmation claim; failure logs cover shared explicit
start_playback, not every internal auto-advance failure. Titles can contain arbitrary
user data; heuristic redaction is not a general secret detector. Existing broader
filter/greeting/promote-rights limitations remain unchanged.

## Compact song-queue logging and ShizuMusic design review

Replaced sparse per-field emoji rows with three compact sections matching the
requested visual hierarchy. All three queue producers supply minimized chat,
requester and resolved-track context, including playlist/radio shared paths.
Source labels are allowlisted; stream mode is explicitly requested, not confirmed.
Known usernames are validated; mismatched requester and destination-chat context
is rejected; absent target metadata is not fabricated. No additional network calls
or persistence changes. Generic activity rows also use single line spacing.

Reviewed ShizuMusic at a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4 (MIT); no source
imported or Python/native transport dependencies added. docs/SHIZUMUSIC_REVIEW.md
records applied ideas and deferred prefetch/history/playlist-summary candidates.
Reference README API-signup instructions were not followed; no external media API
was contacted or configured. No performance or superiority claims.

New layout source contracts observed RED then PASS. Added native layout/escaping,
bounds, missing usernames, cross-chat/wrong-user context and requested-mode tests;
native execution and live Telegram rendering remain unverified (no local cargo).
No CI inspected or waited on. Existing bounded best-effort logger and prior
native/live acceptance gaps remain in effect.

## Started Streaming card and readable colored controls

Matched the requested compact three-line arrow caption. Kept existing semantic
button styles and added readable localized Pause/Resume, Skip, Replay and Stop
labels to the four-control row instead of invisible icon-only text. Replay uses
a built-in English fallback when the new panel key is untranslated. Preserved
callbacks, permissions, five-row layout, three-page menu, ticker and Fiona asset.

Source contract observed RED then PASS. Updated native renderer assertions for
all four labels, paused Resume and three compact caption rows; existing color
matrix and callback checks retained. Python checks are not native execution.
No local cargo or live Telegram validation, and no CI inspection/wait. Actual
button colors/custom emojis depend on Telegram support; compatible fallback
cannot guarantee color rendering on older clients.

## Focused player-quality pass (“make everything better”)

Kept scope reviewable instead of rewriting all features. Added a state-aware
caption renderer wired into initial panels, refreshes and read-only snapshots.
Paused headings now agree with the queue's paused flag. Requesters with known IDs
are linked, missing metadata has readable fallbacks, and metadata control chars
are flattened while Unicode truncation/HTML escaping remain. Generic Audio/Video
streams no longer claim YouTube provenance based solely on StreamKind. A shared
duration label normalizes captions, next-track information and timer buttons,
including returning from menus and ticker updates. LIVE is reserved for radio;
unknown finite-track durations stay Unknown. Original seven locale packs have
matching new status/type/duration/replay keys; other locales use English fallback.
Untitled/unknown requester text currently uses built-in English.

New local contracts observed RED then PASS; added native cases for paused versus
playing, blank metadata, requester HTML/links, single-line metadata and unknown vs
live durations. Existing transport/color/layout/permission tests retained. No
local Rust toolchain, no native or Telegram execution and no CI inspection/wait.
This pass does not complete the deferred rich greetings/button parser/promote
selector or the broader distributed-playback gates. No speedup claims. Snapshot
status is captured at send time; stale events/delivery are not newly solved here.

## Empty /play wrongly displayed channel mode

Root cause: the empty-query branch selected `play_2`, a channel-processing locale
template requiring a channel argument, without formatting it. This was misleading
copy, not evidence that /play routing had switched to channel mode. Replaced it
with dedicated localized usage templates for song/reply and direct-stream input,
formatted with the actual canonical command. Kept existing target/permission gates.
Moved invalid direct-stream URL guidance ahead of the searching-message send so
it does not leave an unnecessary loading message. Also formatted both arguments
in the related /channelplay help template. No channel links/settings are changed.

Source regression observed RED then PASS. Added native renderer regressions for
12 variants across the original seven locales plus unknown-locale fallback,
placeholder removal and command HTML escaping. Native tests not executed locally
(no cargo), no live Telegram validation and no CI checking/waiting. The local
Python suite checks contracts/parity only and is not a native integration claim.

## Purge / delete upgrade

Replaced unbounded inclusive-range allocation followed by a 10,000-ID slice with
validated pre-allocation planning (1000 maximum; strict optional decimal count,
checked arithmetic, same-chat replies, no spill beyond command). `/del` without a
reply no longer silently deletes its command. Both commands now require local
group execution; remote-connected and private-chat deletion is rejected. Existing
admin gate retained; fresh Telegram delete rights for bot/requester rechecked per
batch, preserving the explicit owner/sudo requester exemption. Four process-wide
slots, one per chat, RAII cleanup and a 30-second deadline bound operations.

Removed invented exact deletion counts (deleteMessages skips absent IDs) and the
assumption that every error means an old message. Report accepted-request IDs,
failed/unconfirmed and unsubmitted IDs instead. Stop on uncertain/rejected request
or unverified permissions, no retries. Reports use the existing premium rich
client; operational English text is a known localization gap. Seven-pack help
updated. No new destructive aliases, no background persistence, no replica lease.

Source contracts observed RED then PASS; native planner tests cover invalid,
oversized/overflow boundaries and count semantics; guard tests cover same-chat
contention, global cap and cancellation cleanup; ordinary member rights rejected.
These native tests have not been executed locally (no cargo). Real Telegram
permission revocation, batch failure, flood-wait and timeout integration remain
unverified; Python checks do not substitute for them. No CI inspection or wait.
This increment upgrades /purge and /del, not every command in the bot.

## Continued command upgrade: lock / unlock / locks and imported lock counts

Found two false-success paths: set_lock modified the enforcement cache before
Mongo acknowledgement (and accepted offline success), and /lock ignored save
errors. Added a shared allowlist/bounded case-insensitive parser, stable input
deduplication and a confirmed multi-key write. Known keys in one command update
one document; cache publication follows ACK. The prior single-key API delegates
to the same path. Bounded 64-stripe mutexes serialize local same-chat publication
without growing a per-chat lock registry. No distributed ordering guarantee.
Deterministic IDs protect fresh lock-document creation; existing legacy documents
are updated in place. Unknown keys cannot become Mongo field paths. Import now
counts only confirmed lock writes and warns when unconfirmed; other import sections
are explicitly outside this increment. Seven-pack help/warning copy updated.

Source contracts observed RED then PASS. Added native parser tests for duplicates,
bounds and invalid field-like keys, offline tests preserving previous lock/cache
state, and an isolated real-Mongo test for batching, concurrent writes, chat scope,
invalid-batch rejection, legacy documents and restart loading. Changed the old
in-memory set_lock success assertion to require offline failure, retaining the
other in-memory repository assertions. Native tests were authored but not executed
(no local cargo); Python contracts do not prove native behavior. No CI inspected
or waited on, no live enforcement tests. A lost ACK can leave durable/local state
uncertain. General command authorization remains the existing live Telegram admin
check plus explicit owner/sudo exception. Distributed cache refresh and unrelated
command families remain unfinished.

## Stickers & Memify request: inspection/extraction subset

Added an independent reply-scoped plugin for stickerid, stickerinfo/stinfo,
getsticker static PNG and getvideo existing-MP4 extraction, plus /stickers help.
Routed through the existing command dispatcher after global gates. Help now has
23 categories (9 music + 14 management/tools) and still four columns, with a
new distinct premium icon and colored validated pack URL button. No photo/player
assets, permissions, commands in other families or dependency versions changed.

Download metadata and streaming bytes are bounded; a custom AsyncWrite buffer
refuses oversize content. Two job slots, stage timeouts, same-chat/protected checks,
image decoding limits and worker-owned capacity reduce media processing hazards.
The worker is not forcibly killed: memory/dimension limits bound this static path.
No URLs, shell/ffmpeg, pack mutations or ownership assumptions. GIF/WebM conversion,
kang/unkang and mmf are clearly deferred in help, not registered placeholder commands.
Pack links are validated and use the custom-emoji link kind when appropriate.

Source contracts observed RED then PASS. Added native tests for protected/scope
checks, pack-link validation, exact download buffer cap and PNG pixel/signature,
corrupt input and dimension-limit rejection. Native tests not run (no local cargo);
no Telegram uploads/downloads or live integration executed. No CI checked/waited.
Reviewed locked Teloxide v0.17.0 File/Sticker type definitions for field and flag
compatibility; no upstream code imported. Request completion is partial: only the
implemented subset is claimed, with English UI and no measured speedup claims.

## Quotly request: local static quote increment

Implemented q/quotly and owner-only custom qt with strict bounded option parsing,
hex/named/palette-random backgrounds, readable foreground contrast, bounded font
size/bold custom text and optional available reply preview. Source-built quotes
carry actual Telegram sender/chat ID and message ID. Custom output is labelled;
no arbitrary-user attribution override, quote API, image URL or avatar requests.
Static text/captions only. Animation and URL backgrounds explicitly deferred.

Reused existing image/ab_glyph dependencies, bundled font assets and shared text
measuring/drawing helpers (visibility-only change; Fiona rendering unchanged).
Reused protected/same-chat inspection from sticker tools, now crate-visible.
A fixed 512px canvas, 600-character input cap, checked line widths/heights, PNG
size limit and worker-owned two-job semaphore bound local rendering. Glyph and
complex-script checks reject unsupported text instead of dropping content. Reply
preview is best-effort from included nested payloads; Bot API nested-reply omission
is disclosed. Long names may be shortened, with numeric provenance retained.
No claim that resulting images verify identity or reproduce rich text entities.

Four-column Help now has 24 categories (9 music + 15 management/tools) and a
new distinct premium icon. UI initially English. Source contracts observed RED
then PASS. Added native tests for strict parsing/colors/contrast, protected and
cross-chat/nested source rejection, genuine sender provenance, paragraph wrapping,
line overflow, glyph/control rejection, PNG signature/dimensions/pixels and reply
preview rendering. Native tests not executed (no cargo), no live Telegram test,
no CI inspection/wait. No external source code or new dependency imported.

## Quotly completion: animation, guarded image frame and unverified attribution

Completed the remaining switches in the latest quote request, not all previously
deferred sticker-pack/memify features. q/qt now accept animation and slide/fade/
pop/bounce, restricted image URLs, and requested usernames. qt remains configured-
owner-only. Requested attribution never replaces original sender/custom labelling
and has an explicit, fitted unverified marker. No lookup fabricates a user identity.

Added quote_media: HTTPS host allowlist, public IPv4 DNS validation/pinning,
no proxy/redirect/credential/query support, bounded downloads and background decode.
Image is framed around an opaque contrast-checked text panel. This intentionally
restricts arbitrary URL support and does not add third-party quote services.
Encoding uses fixed arguments/filters, private tempdir, 30-frame/2-second/one-thread
VP9 output, byte cap, ten-second deadline and kill-on-drop cleanup. Root Dockerfile
already includes FFmpeg. Moved existing locked tempfile from dev-only to runtime
without changing its resolved version (MIT/Apache-2.0 dependency); no downloaded
encoder is bundled with Git/deployment artifacts. Existing static/script/nested-
reply limitations are retained and current README/help updated, not contradicted.

Source contracts observed RED then PASS. Added native URL/IP policy, complete
option parser and frame/attribution renderer cases, plus an ignored real native
ffmpeg/ffprobe encoder fixture. Local cargo/ffprobe remain unavailable, so these
Rust tests were not executed. Installed imageio-ffmpeg 0.8.2 only in /tmp for a
local test binary: the new opt-in Python integration encoded AND decoded all four
actual Rust filter strings with real FFmpeg n9.0.2-17-g2a571b6068-20260930.
All four passed: 512x512, VP9, 30 frames, no audio, two
seconds and <=256 KiB. This validates filters/encoding, not Rust compilation,
protected-source transport, actual quote typography, URL download integration or
Telegram upload. No live Telegram testing and no CI inspection/wait. FFmpeg binary
and 68MB wheel are outside the repo and not included in the patch. Version-pinned
production Rust/native validation remains an acceptance gate before merge.

## Global Actions: owner controls and durable action ledger

Added owner-only gmute/ungmute/gmuted, gban/ungban/gbanned (gbannedusers alias),
scoped confirmed bulk clears, status inspection and a help category. Mongo-first
policy CAS and pending/applied group ledger replace the old cache-first gban
commands. Mute deletes new/edited messages; ban fanout and recorded-only unban
report partial results instead of claiming universal coverage. Unknown outcomes
retain fences without automatic retries. Removed unused unfenced legacy writers.
Architecture, acceptance gates and single-process/isolated-database limitations
are in `docs/GLOBAL_ACTIONS.md`. Native and live integration remain unverified;
Python source contracts are not substitutes. No CI checked.

## Quotly / Global Actions usability follow-up

Example-first help and help aliases; consistent reply-quote styling options and
standalone animation effects; literal custom text after `--`; long-token wrapping,
size-16 minimum adaptive body fit, centered short text and rounded plain-sticker
corners. Source identity, protected-content checks, contrast and bounded work remain.

Global single actions accept bounded optional reasons stored within policy CAS.
Mute receipts focus on deletion policy; ban receipts identify partial/stopped work
and show bounded per-group notes. Status can inspect an in-progress action and
shows a sample of recorded group IDs plus the last supplied reason. Owner checks,
scoped bulk confirmation, pending-action fencing and no-blind-retry remain intact.
Added source wiring checks and native behavioral test cases; the latter remain
unexecuted without a toolchain. Python/FFmpeg and Rust syntax parsing do not establish
native type correctness, rendered visual quality or live Mongo/Telegram behavior.

## Assistant control panel: bounded, owner-only diagnostics

Added private fleet pagination and per-slot guidance, current-group assistant
membership/permission checks, and help routing before sudo authorization. Existing
active call/sticky assignment reads do not allocate or fail over assistants. Unknown
API outcomes remain unknown, with two concurrent checks and bounded requests.
No account lifecycle, health mutation, membership change or credential commands.
Read-only manager helpers have native cases for one-based mapping and stale
assignment inspection; source tests exercise contracts only. This is an independently
implemented operational UI over existing Aoi-derived facilities, not a claim of
all-repository feature parity. Details: `docs/ASSISTANT_CONTROLS.md`.

The interrupted playlist-pagination increment was deferred when the user switched
to assistant controls. Only its newly created uncommitted RED test scaffold was
removed; no pre-existing test or playlist implementation was changed.

## Chisa branding cleanup and richer player caption

Replaced old visible player-renderer heading/footer and artist fallback with Chisa,
plus remaining display-brand strings in translations, the web greeting and startup
text. Translation import tooling now emits Chisa rather than reintroducing the old
brand. No source attribution, repository/package identifiers or keepalive user-agent
were renamed. Native test fixtures and the web-brand contract reflect the requested
identity change.

The shared live/snapshot caption retains its three compact arrow rows and blockquote,
with a Chisa status heading, bold title link, code-formatted duration and italic stream
type. Requester links, safe escaping, premium fallback, Fiona artwork and semantic
colored controls are preserved. Added a renderer-version cache salt to bypass stale
old-brand cards without destructive cache cleanup. Previously sent Telegram messages
are not bulk edited. Source tests cover brand surfaces and cache/caption wiring;
native rendering/Telegram visual verification remains unperformed locally.

## Language quality and 50-catalogue expansion

Added Bulgarian, Slovak and Filipino draft starter packs with actual translated
navigation, start, save-error and ping/resource screens. Filled the player-label,
source-type, duration-fallback and core transport-control gap in 40 existing packs;
the seven original player packs are preserved. No English catalogue padding or
new external translation service/import was used. Existing Fiona attribution remains.

Runtime fallback now rejects blank/incompatible numbered placeholders while allowing
argument reordering. Added executable YAML audit and negative/positive audit cases,
new persisted-locale contracts and native runtime fallback cases. Updated the exact
catalogue-count assertion from 47 to 50 for the intentional additions. Coverage counts
and honest incomplete-English/native-review limitations are in `docs/LANGUAGE_COVERAGE.md`.

## Default Chisa links and remaining core player-menu labels

Changed runtime/example defaults: SUPPORT_GROUP -> https://t.me/ChisaSupport and
SUPPORT_CHANNEL -> https://t.me/ChisaUpdates. Environment overrides remain authoritative;
no live deployment configuration or channel membership was changed. Native config
cases assert both defaults and normalized custom overrides, with source contracts
for correct button-field routing. Updates labels are explicit in original packs.

Added independently drafted replay/playlist/menu/suggestion/autoplay state labels
and Support/Updates labels across the 43 expanded/starter catalogues. Placeholder
and YAML audits remain mandatory local checks; no English padding or claim of
complete feature translation. Coverage counts refreshed in docs/LANGUAGE_COVERAGE.md.

## Hide Dev from the start keyboard

Removed the owner/developer-profile row and its owner-ID dependency from the shared
private `/start` keyboard in every language. Four non-empty rows remain: Add Me,
Updates/Support, Language and Commands. Language now uses explicit primary styling.
The group start keyboard already contained no Dev/owner row and remains unchanged.
Dev command permissions/help, attribution and all previous local work are preserved.

Updated the prior source contract that required a conditional owner row to assert
its requested removal. Native cases now enumerate every loaded language with zero,
one and multiple configured owners, asserting four-row layout, support/update URLs,
no profile/repository link and explicit button styles. Native cases are not executed
without a Rust toolchain; Python contracts and syntax parsing are not substitutes.
No migration/bulk-edit of previously sent start messages is attempted.

## Approved start-message polish

Applied the user's approved English start copy: retain the existing soundtrack
headline and Chisa mention, separate playlists from welcome/AFK, use cleaner provider
separators, and keep Commands as the call to action. The greeting and CTA sit outside
the feature blockquote, which the existing renderer makes expandable. Preserved
premium emoji IDs/plain fallbacks and dynamic identity; no Dev button was restored.
Other locales retain their translated start copy rather than receiving English text.
Local source contracts assert approved grouping; live Telegram layout is unverified.

## New mobile player caption/control layout

Replaced the caption's repeated title-field row with a dedicated bold linked track
heading under Chisa/status, keeping duration/requester in a compact blockquote and
Up Next separate. Split four transport controls into two two-button rows; retain all
ten callbacks across six rows and existing authorization/state semantics. Fiona
artwork is preserved. No external Richgram integration is claimed: this uses the
existing styled/custom-emoji rich Bot API transport.

STOP already mapped to the user-supplied 6066654031588107383. Added native tests for
the exact player stop icon/action/style and rich versus plain serialization (⏹),
plus mobile layout/state cases. Updated prior four-control-row native expectations
for the explicitly requested redesign. Native/live rendering remains unverified.

Workspace note: on this turn local Git showed only the initial commit and most
project files untracked, despite the prior reported push. No history/index repair,
reset, commit or push was attempted; changes were made locally to existing files.

### Player release polish and Git reconciliation

Added native coverage for every loaded locale in paused/playing and autoplay
states. Non-finite progress now displays the beginning rather than falsely looking
complete; out-of-range finite values are clamped. Paused progress uses primary
rather than active/success styling. No playback events or ownership were changed.

After the user authorized a push, fetched the existing remote branch, verified the
local initial commit was its ancestor and the index had no staged changes, then
fast-forwarded the same branch metadata and aligned the index. SHA-256 comparisons
verified all 241 remote-tracked project files stayed byte-identical through this
metadata operation. No working-tree reset, force push, history rewrite or branch
switch was performed. The recovered diff contains only the intended player changes.

## Screenshot-driven automatic-player path correction

The screenshot's icon-only four-button player matched a second sender in VoiceEngine's
successful automatic-advance path. That sender used Teloxide's plain keyboard and an
older caption formatter, bypassing all shared rich-player changes. Wired the existing
PanelManager/TgRichClient clones into VoiceEngine via a single-assignment runtime slot
and routed successful advancement through spawn_now_playing. Manual playback and
automatic advancement now share renderer, active-panel registry, rich controls,
localization and ticker. Removed the unused legacy compatibility keyboard helper.
No new messaging service/library or callback syntax was introduced.

The UI publish path checks current queue identity/stream before rendering, ignores
stopped/replaced snapshots, and logs only static failures without replay or duplicate
legacy sends. This snapshot check does not solve concurrent lifecycle/generation
fencing; changes during image download/delivery remain a known race. Existing panel
replacement semantics (delete old before sending new) remain, including the risk of
no panel after delivery failure. Playback advancement semantics were not redesigned.

Source contracts verify automatic-path wiring and absence of the old sender. Native
cases cover shared registry identity, first attachment, stopped queues and stale
tracks without network. Those cases remain unexecuted here; real autoplay, image
sending, fallback permissions and audible playback need Telegram/native integration
verification. Old already-posted legacy messages are not discovered or bulk-deleted.

## Premium player metadata follow-up

Replaced arrow-only duration/requester bullets with CLOCK_DURATION and USER premium
registry icons; a MUSIC_NOTE icon leads the dedicated track title. Existing status,
Autoplay attribution and colored button icons remain. Up Next's duration/requester
icons are upgraded in its localized template before argument interpolation, so
user-provided emoji/name/title contents are never rewritten. Premium disabling keeps
plain glyph fallbacks; actual custom-emoji display depends on Telegram capabilities.
Shortened only the English/default empty queue footer; other translations retain
their localized copy and placeholder structure.

Added source contracts and native cases for metadata icons, escaped literal user
content and Up Next. Native/runtime Telegram verification remains outstanding. This
increment preserves the pending automatic-track shared-player wiring fix.

## Correct /update repository and stop misleading restart behavior

Removed the hard-coded MrZyro release endpoint from the owner update handler.
GITHUB_REPO is now the only configured release identity, with Chisa's repository
as the default. Added strict public-GitHub repo parsing and native invalid-host,
credential/query/fragment/path cases. Preserve upstream/license attribution.

The release API client refuses redirects, bounds time/body size, escapes and bounds
release metadata, and constructs its public link from validated repo/tag rather than
trusting response html_url. Raw network errors are not echoed. Missing/inaccessible
releases never fall back to upstream. /update and aliases are check-only: no exit,
restart or installation; /restart remains separately explicit. Seven core locale
messages now say check-only in their language instead of claiming a downloaded
binary/restart. Other packs retain English fallback. Errors currently use clear
English rather than pretending full translation coverage.

Existing native authorization gates remain. Source contracts check configured
routing, no exit and repo validation; native parsing cases remain unexecuted without
a Rust toolchain. No live GitHub release/API, restart or installation test ran.
Earlier uncommitted autoplay/premium player changes remain in place. Local Git again
shows only the initial commit plus project files; no index/history repair or push
was attempted for this local correction.

## Combined player/release polish push

Reviewed the pending screenshot-driven automatic-player fix, premium metadata and
configured-repository update handler together. Added panic-free release-page URL
construction with bounded tags, rejected control/dot segments and preserved host/repo
identity for tags containing URL delimiters; metadata cannot supply an alternate URL.
Owner authorization, callback IDs, start copy and support/updates links are unchanged.

After push authorization, fetched the same remote branch and verified the initial
local commit was its ancestor and the index had no staged changes. Fast-forwarded
only the current branch metadata/index; SHA-256 comparison verified every remote-
tracked project file was unchanged by reconciliation. No forced push, history rewrite,
branch switch or worktree reset. The combined diff contains only the pending feature
fixes, associated contracts, locale check-only messages and documentation.

Release gates remain explicit: Python/source checks, YAML audit and Rust syntax parse
are local evidence only, not native compilation, audible playback, deployment or
Telegram/GitHub API integration. No CI checks were requested or performed.

## Rich next-track preview and complete Telegram button treatment

Up Next is now a distinct blockquote preview within the player caption, with its
localized heading, a new title line, code duration and registered premium metadata
icons. Empty queue/autoplay states use queue/sparkle registry icons. Title and
requester escaping, localization arguments, current-player identity and ticker
remain shared; there is no duplicate standalone next-track message or prefetch job.

Added a one-tap queue control beside Close using the existing GetQueued callback;
the six-row layout becomes 1/2/2/2/2/2 buttons without changing transport callbacks.
Filled all previously unstyled previous/next controls-menu navigation buttons with
explicit primary style. All existing custom emoji IDs, including the exact Stop ID,
remain. Added native rich/plain serialization checks for every main/menu control
and preview/escaping cases. Updated existing layout assertions for the intentional
Queue addition, retaining all earlier transport/callback contracts.

Local source, syntax and catalogue checks are not native or live Telegram validation.
Custom emoji availability is a platform/account/client capability, not something a
code change can force. No new Richgram dependency or production deployment is claimed.

## GitHub 403 clarity and pending rich-player push

Classify 429, and 403 with x-ratelimit-remaining=0, as rate-limit responses. A generic
403 instead reports an unconfirmed access/hosting-policy refusal without guessing
that it must be rate limiting. All error paths remain check-only with no automatic
retry/restart and now include the validated repository releases-page link. Updated
the seven legacy translated failure strings to remove the false claim that the API
is the only way to know about updates. No GitHub token input or external endpoint
fallback was introduced; existing owner gates remain.

Added native status/header cases and source contracts. Source checks cannot prove
live GitHub access, deployment version or Telegram appearance. The reported old text
is consistent with an older running build; pushing source alone is not deployment.
This push also includes the pending rich Up Next preview and complete menu styles.
