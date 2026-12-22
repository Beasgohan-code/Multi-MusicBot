# Source comparison and upgrade scope

Reference inspected: [MrZyro/AoiTgMusicBot](https://github.com/MrZyro/AoiTgMusicBot/tree/0f1a1306d24927101577440bec8c3c7a2ea87405),
Python snapshot `0f1a1306d24927101577440bec8c3c7a2ea87405`.
Our Rust baseline: `ec4444f3cd65c477fa006688f8546708d8539445`, recorded in UPSTREAM.json.
This is a source comparison, **not a performance benchmark or live feature certification**.
No Python runtime/plugin code was copied into the bot during this comparison.

| Area | Python source | Current Rust source | Assessment |
| --- | --- | --- | --- |
| Bot/voice stack | README and requirements describe Kurigram + PyTgCalls | Cargo.toml uses Teloxide + optional Ferogram/TgCalls, native voice on by default | Different transports; command names do not prove equivalent native behavior |
| Music controls | AoiMusic/plugins/play and admins | src/plugins/play, admins; core/music | Both contain playback/queue/control logic; live join/stream/end/recovery not compared |
| Moderation | AoiMusic/plugins/manage | src/plugins/manage | Both contain group-management code; permissions and failure cases need integration acceptance |
| Background behavior | AoiMusic/plugins/misc/seeker.py includes timed cleanup loops | src/main.rs wires background work and voice callbacks | Recovery semantics cannot be assumed identical |
| UI/localization | strings, assets and rich-message utilities | strings, assets and src/utils/rich_* | Rust retains inherited translations/templates with local visible-name patches; rendered/mobile parity unverified |
| Help parity | Python command catalogue and plugin handlers | tests/command_inventory.rs searches source literals | Rust test explicitly excludes addplaylist, ai, dj, aidj, djauto, identify, songname, persona, chatbot, aichat; do not advertise these as working Rust features |
| Persistence | README describes async Motor MongoDB | src/core/database uses Rust MongoDB driver | Shared naming is not proof of schema/migration compatibility; use isolated test DB |
| Deployment | Python Dockerfile/start/Flask app.py | Rust multi-stage Dockerfile/Axum plus local Render blueprint | Current Docker command corrected to published port 8080; no deployed acceptance |
| Attribution | Python LICENSE: MIT, copyright 2024 TheTeamVivek | Rust Cargo.toml declares MIT, no standalone upstream LICENSE | Preserve provenance; full asset/dependency license review remains open |

## This upgrade

- Added `scripts/doctor.py`: offline environment preflight, aggregate actionable
  errors, numeric ranges, placeholder rejection, session-list checks, Mongo/media
  URI checks, compatibility aliases and HTTP/default-database warnings.
- Output contains setting names and fixed messages, never credential/URI values.
  Exit 1 on errors, 0 on syntactically acceptable configuration. No network calls,
  .env loading, authentication or claims of live readiness. It is an optional
  operator tool, not a replacement for the Rust configuration loader.
- Added offline checks on pushes/PRs; the inherited release workflow is unchanged.
- Corrected Quick Start and Docker instructions; added links to verification limits.

## Evidence and next gates

Observed missing doctor module RED before implementation. Thirteen offline tests
PASS, including subprocess JSON/exit behavior and secret non-disclosure. Startup
helper shell syntax passes. Original/intentional-patch hashes still validated.
Rust build/native tests, container build, Mongo/Telegram/media access, browser
rendering and real playback are NOT RUN in this sandbox (Cargo/Docker absent;
network allowlist excludes crates.io/Telegram). No playback or performance win
is claimed, and the new CI workflow has not yet been observed running remotely.

Next: run native build/test on provisioned CI, then test unauthorized moderation,
revoked assistants, concurrent playback/recovery and queue persistence. Only then
consider missing AI/DJ/recognition features, with separate provider credentials,
permissions, cost controls and tests. Do not mix Python Telegram namespaces or
silently add externally executed plugins to chase feature-count parity.

## Fiona / Kafka / Nobara source review

Pinned sources inspected in this increment:

- [Fiona](https://github.com/Beasgohan-code/Fiona/tree/3a56002f9ed74d209c5ea2e1a4008b29c848a410):
  `music/AoiMusic/utils/rich_panels.py`, player source, logger and tests reviewed
  across this session. Its panel module includes a mirror path used by `/player`
  that does not replace the ticking primary panel. Our earlier `/player` alias
  only emitted queue text even though photo generation already existed.
- [Kafka master](https://github.com/Eldian-Network/Kafka/tree/79d447fb9ca3d7894154dc6dcebd5bfa598d6965):
  tree has `Yumeko/modules` (admin, AFK, antiflood, anime, games, chatbot, etc.)
  and a separate `Yumeko_Music` tree. The inspected `Yumeko/modules/start.py`
  is commented-out code, not evidence of active startup handlers.
- [Nobara master](https://github.com/Eldian-Network/Nobara/tree/e711418700d34ef7ea651b483f9f76ac5345853c):
  tree lists similar management/anime/game modules; the inspected
  `Nobara/modules/start.py` is also commented out. GitHub reports MIT for Nobara;
  Kafka has no detected license. No code/assets from either were imported.

These are intentionally scoped source findings. Module filenames do not prove
working features, safe permissions or performance. There is no basis here to
claim this Rust bot outperforms those bots, implements every anime/game/AI feature,
or has full parity. “master” is the default branch of both Kafka and Nobara;
if it also names a separate requested repository, its exact URL is still needed.

### New Rust feature: player-image snapshots

`/player`, `/playing`, `/cplayer`, `/cplaying` now attempt to send the actual
album-driven Fiona-style photo when the resolved queue has a track and the voice
engine reports an active call. `/queue` and `/cqueue` retain their text UI. Shared
photo/text delivery was extracted from the existing live-panel path rather than
copying its implementation. The original photo-failure text fallback remains.

Snapshots are explicitly marked **not live**, do not take over the active-panel
registry, delete the original panel or start another ticker. They intentionally
omit transport buttons: the primary live panel remains the control surface,
avoiding new cross-chat/channel callback routing. Source queue/channel selection
remains the existing handler logic. No AI provider, external API, Python runtime,
new media source or dependency was added. Engine-active means internal state,
not new proof that listeners can hear audio. Repeated requests create separate
snapshots; existing command rate-control behavior is unchanged.

One static snapshot contract observed RED before implementation, then PASS.
All 25 offline tests pass; shell syntax and diff checks pass. A native no-track
snapshot test asserts the existing primary panel remains untouched before any
network request; it is added but NOT RUN here. Rust compilation,
new native behavior, upload failure handling and live Telegram snapshot/primary
panel coexistence are NOT RUN locally (Cargo/Docker absent). Prior user-provided
Render logs prove an earlier native release/image build, not this revision.
Before acceptance: test normal/paused/no-track/stale-queue/channel cases, failing
photo upload, repeated requests and original-panel ticking/callback permissions.


### Richgram / Nextgram compatibility decision

Reviewed [Nextgram README](https://github.com/Badmunda05/nextgram/tree/b2e7f2516f5b78e07971dc940c785c13a9714352):
Python pip package and framework adapters, not a drop-in Rust dependency. Its
README requires compatible clients for native rich widgets and notes HTTP rich
edits are not verified live. We retained the Rust Bot API renderer rather than
claiming SDK integration or enabling unverified widget endpoints. New shared
Unicode normalization closes literal tg-emoji tags in localized rich screens,
while preserving custom-mode IDs and ordinary HTML. See REPLACEMENT.md for scope
and current evidence: 30 offline checks; native/live tests still not run locally.


### Native rich API source verification (supersedes previous fallback-only scope)

Official tdlib/telegram-bot-api Client.cpp at 5df614c91dab8662cfbb24a501ec89949fdcfebb
confirms sendRichMessage plus rich_message.html, table serialization and expandable
blockquote entities. Native startup logging now uses that API with explicit
rejection-only compatible fallback. The Python SDK is still not integrated.
Public /start remains a banner caption with heading/expandable HTML; it is not
claimed as a native rich table. Native Telegram/client acceptance remains pending.

## Eldian-Network follow-up: pinned source review

Scope: inspected public source, not deployed behavior, performance or a security
audit. No Eldian implementation copied in this increment.

| Reference | Immutable revision | Observations from inspected files |
| --- | --- | --- |
| [Kafka](https://github.com/Eldian-Network/Kafka/tree/79d447fb9ca3d7894154dc6dcebd5bfa598d6965) | `79d447fb9ca3d7894154dc6dcebd5bfa598d6965` | `Yumeko_Music/plugins/tools/queue.py` and `utils/inline/queue.py` provide group/channel queue cards, timer callbacks and queued-track navigation; some exceptions swallowed, periodically edited messages. `Yumeko/helper/on_start.py` persists restart-message IDs in JSON and clears downloads. Requirements include Pyrofork/PyTgCalls/Motor plus multiple HTTP clients. GitHub metadata reports no license: reference-only, no source reuse. |
| [Nobara](https://github.com/Eldian-Network/Nobara/tree/e711418700d34ef7ea651b483f9f76ac5345853c) | `e711418700d34ef7ea651b483f9f76ac5345853c` | Inspected `Nobara/modules/start.py` is entirely commented out, so it is not evidence of an active welcome handler. `helper/on_start.py` contains restart-message JSON persistence and download cleanup; requirements list Pyrofork/Motor and several API/HTTP libraries. MIT metadata, but no code copied. |
| EldianXMusic | No commit available | GitHub commit API reports repository empty (409); no implementation or parity assessment possible. |

Our current Rust implementation has a shared rich/photo client, bounded image
reader, opt-in lifecycle logger, startup backlog clearing, runtime self-ping and
native voice feature. Those facts do not establish superiority in playback,
recovery, throughput, resource use or deployment reliability. Kafka's timer UI
and restart correlation are useful product references, but blindly importing
periodic edit loops or clearing downloads could introduce races/data loss. A
restart indicator must not claim success before actual readiness.

### Implemented after review

- Shared sendMessage now rejects missing, zero, negative, nonnumeric and overflowing
  acknowledgement IDs instead of returning Ok(0) or truncating an i64 to i32.
  Invalid results do not populate message bookkeeping or trigger an internal retry.
- Shared JSON API error propagation exposes method/error code rather than raw
  server description, which could echo private input or destination data.
- This is a focused functional/privacy improvement in our own client, not evidence
  that Eldian bots contain the same bug or that our whole system is superior.

### Verification gaps and next gates

70 local Python checks pass; native real-HTTP tests added for invalid IDs,
confirmed success and malicious error-description non-disclosure. Native CI at
6d3baf9 reported failure in the native-test step (contracts passed). This workspace
cannot retrieve Actions logs from the external blob/results hosts; annotations
show exit101 only, so root cause is unknown. Newer 1a29787 runs were still in
progress when inspected. Neither test success nor cause/remediation is inferred.
Current native CI must pass before merge, then live Telegram/Mongo/voice tests
must verify authorized/unauthorized controls, stale callbacks, stop/end correlation
and recovery. No broad rewrite, clone factory, unlicensed import or forced restart
was introduced. Photo/upload error paths and direct Teloxide calls still need
their own acknowledgement/privacy audit; this patch does not claim to cover them.

## Fiona streaming-card polish

Re-reviewed pinned Fiona `music/AoiMusic/utils/rich_panels.py` at
3a56002f9ed74d209c5ea2e1a4008b29c848a410: `_rows` already uses primary transport/
menu buttons, success playlist, danger stop/close; disabled autoplay has an empty
style. `_body` bounds title to40 and puts heading/metadata inside a blockquote.
Our change preserves callback strings and Fiona image renderer, sets Autoplay OFF
to primary blue and ON to success green, and keeps destructive actions danger red.
Heading now stands outside metadata blockquote, title preview allows72 Unicode
scalars instead of48, and duration/type share a line. Automatic/system requester
ID0 gets the AI icon; requester display text is retained and escaped, not invented.

Added147 original source emoji pairs from Fiona custom_emoji_pack.py's initial
literal list, extracted using ast.literal_eval without executing source. New base
layer adds85 normalized glyph mappings not present in the four supplemental packs;
later supplemental mapping priority is unchanged. Hash/provenance/license in
assets/emoji/UPSTREAM.json. This broadens premium text/semantic lookup coverage,
not bot eligibility or direct-Teloxide coverage. Actual color/emoji appearance
varies by Telegram client and permissions. No claim that this is universally
better or that live playback was tested.

## Refreshed Aoi Python review and focused Rust upgrade

GitHub main is still0f1a1306d24927101577440bec8c3c7a2ea87405 (MIT). Re-read
AoiMusic/plugins/bot/start.py, plugins/tools/ping.py and utils/premium_emoji.py.
The start module contains multiple rich/button/media flows; ping includes resource
stats and a text fallback; emoji helpers centralize custom HTML/buttons. Our
classic photo ping and Unicode override are intentionally preserved, not replaced
with a Python runtime or a cosmetic compatibility claim.

| Area | Our implementation and limits |
| --- | --- |
| Voice/music | Native Rust queue/control transport; offline/native CI exists. No live join/end/reconnect parity or performance win established. |
| Moderation | Mongo-backed opt-in Guardian extends delayed edit/media controls; explicit permissions/revision checks. Real-Mongo claim test passed at427cfce; production Telegram deletion not certified. |
| Localization |47 selectable packs, but only original7 are key-complete. New40 remain partly translated; source-derived expansion tracked, not silently filled with English. |
| Premium UI | Fiona-pinned data, shared conversion and explicit override. This increment includes saved media-note captions and explicit /report notifications; unknown glyphs/images/remaining direct sends are outside scope. |
| Tag-all | New per-chat session ownership, duplicate-start rejection, cancellation retaining ownership until completion, /tagstatus confirmed progress, deduplicated recipient IDs and per-batch moderator recheck. Process-local; does not resume after restart or claim exhaustive member enumeration. |

Tag-all improvements address our own observed flag race: an old task could clear
a shared boolean while a newer task was running. A lease now owns one registry
entry and releases it by identity on drop. Cancellation cannot recall an already
in-flight Telegram request. Failed/unknown sends stop without retry or counting
that batch. Long custom text/emoji names cannot silently remove links while still
increasing the confirmed count: over-budget batches fall back to compact ID links.
No upstream code copied. New progress/duplicate/completion notices are currently
English; existing source-pack help advertises /tagstatus in original7 languages.

This is not "everything complete": AI/DJ/recognition features remain excluded,
remaining language strings need translation, and native voice/recovery requires
live acceptance. Existing successful prior native CI is not evidence that this
new source passed; this increment must run its own CI before merge.
