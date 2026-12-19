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
