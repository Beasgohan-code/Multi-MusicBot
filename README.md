# Multi MusicBot (Rust)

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
