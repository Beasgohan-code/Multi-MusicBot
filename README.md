# MultiMusicBot

### One control bot. Independent clone bots. A shared, secure music platform.

MultiMusicBot is a Telegram-first bot-hosting platform in development. The goal is to let an owner connect a BotFather-created bot, configure its identity and modules, and operate an isolated music and group-management bot without deploying a separate codebase.

**Status: Phase 0 engineering prototype. Not production-ready.** Local queue, lease, child-process and UI tests exist. Real Telegram audio playback, crash reconciliation and Render feasibility have not passed live acceptance. This repository does not yet offer a working `/clone` flow or a deployed dashboard.

## Deploy the complete Playeon bot + WebApp together

**Use the root `Dockerfile`—the only Dockerfile in this repository.** It packages the actual attributed Playeon Telegram bot, full Next.js 2D/3D WebApp, FFmpeg/yt-dlp and an Nginx HTTP/WebSocket gateway in **one container, one Render service, one public URL**. It is not a frontend-only demo. Both application sources are copied; the bot and web retain the same patched upstream snapshot. Alternate image paths and split-deployment files have been removed.

### Render settings

- **New → Web Service → this repo**, branch `arena/2a88ec45-multi-musicbot`.
- Runtime **Docker**, Dockerfile path **`Dockerfile`**, build context **repository root**. Leave Docker Command empty so the supplied supervisor starts the complete stack.
- Choose an operator-approved paid instance and mount a **1 GB persistent disk at `/var/data`** for the bot session. Keep **one instance** and no other bot process using this token. Review costs before creating anything.
- Set health check **`/health`**. Render's `PORT` is used automatically. The combined health endpoint requires both bot and web to respond. Overlapping health requests share one pending probe; after settlement the next request probes afresh rather than using a cached healthy result. It returns 503 during shutdown, including when an older in-flight probe finishes successfully; rejected probes return a sanitized unready response.
- Alternatively use **New → Blueprint**, root `render.yaml`, which now creates this same **single-service** deployment and generates the signing secret. MongoDB and Redis must be provisioned separately; neither is embedded in the container.

### Environment values to enter

Copy field names from [deploy/render/bot.env.example](deploy/render/bot.env.example), but enter secrets in Render settings—not Git or chat.

| Variable | Value |
|---|---|
| `PUBLIC_APP_URL` | **`https://multi-musicbot.onrender.com`** (your supplied URL, now the default); no `/room`, query or credentials |
| `BOT_USERNAME` | Your Telegram bot username **without `@`** |
| `API_ID` | Your Telegram application's numeric API ID |
| `API_HASH` | Your Telegram application's API hash; secret |
| `BOT_TOKEN` | Your dedicated test bot token from BotFather; secret |
| `ROOM_JWT_SECRET` | Generate a random signing key; use the command below. Blueprint generates this automatically |
| `MONGO_URI` | Restricted dedicated test MongoDB connection URI |
| `REDIS_URL` | Dedicated Redis connection URI; preferably `rediss://` for TLS |
| `DEV_IDS` | Optional: your numeric Telegram user ID; comma-separated if more than one |

Generate the signing secret **locally** and paste its output into Render's secret field only:

```sh
node -e "console.log(require('crypto').randomBytes(32).toString('hex'))"
```

Defaults already in `Dockerfile`: `NODE_ENV=production`, `MONGO_DB=playeon_test`, `SESSION_NAME=/var/data/playeon-session`, AI disabled, media concurrency 2 and queue cap 20. `TELEGRAM_BOT_ID`, both service origins and browser-public variables are derived; you do **not** need to enter assistant sessions, separate WebApp URLs or Python VC grants for this Playeon deployment. Keep `DEV_MODE` unset. `PUBLIC_APP_URL` and `BOT_USERNAME` must be available **during Docker build** too (the Dockerfile declares them as public build arguments); changing either requires a **rebuild**, not just restart. Render supplies Docker build arguments from matching service environment values. Verify your assigned service URL after creation; correct any mismatch and rebuild.

In BotFather configure a Mini App with **short name `room`**, using **`PUBLIC_APP_URL/room`** as its URL and your domain as required by Telegram. Start the bot in a private test group; use `/start` and `/room`, then test authorized media through Telegram. Ordinary browser access has no signed Telegram initData. No secrets, tokens or full authenticated room/media URLs belong in screenshots/logs/issues.

For Docker locally, supply the two public build arguments and a protected ignored environment file, then mount the session directory:

```sh
docker build \
  --build-arg PUBLIC_APP_URL=https://your-test-domain.example \
  --build-arg BOT_USERNAME=YourTestBot -t multimusicbot-full .
docker run --rm --env-file .env.full -p 10000:10000 \
  --mount type=volume,src=playeon-session,dst=/var/data multimusicbot-full
```

**Evidence and limits:** root checks pass, with actual loopback HTTP tests for combined readiness. Docker/Nginx execution, real Mongo/Redis/Telegram playback and Render deployment are **not yet verified** here (no Docker engine). Startup checks deny missing/unsafe configuration and development bypass; original upstream room/media-token transport, web lint failures and broader auth/logging/recovery review remain open. Rooms remain in memory across this personal-test application: restart is not seamless recovery. Original author **Sushi / Playeon Project**, credits and license are preserved; commercial use needs written permission. This packages the **complete upstream browser application**, not the still-unfinished multi-tenant factory, owner mode application, or our Python native-VC integration. The native-VC source remains available for local development; it has no separate deployment image. No production-ready or native-VC playback claim is made by this container.

### Troubleshooting Render build/startup errors

**`Cannot find module './logs/userStarted.js'` (and seven other logger imports):** the former `.dockerignore` rule `**/logs` accidentally excluded real `src/services/logs/*.ts` source. This is fixed by excluding only known runtime-log directories and `*.log` files, not every folder called `logs`. Do not change those valid `.js` TypeScript imports or add stubs. A Docker-compatible context filter reproduces all eight errors with the old rules; the corrected filtered source passes the real bot TypeScript compiler. Regression tests check every pinned bot/web source path plus secret/build/runtime-log exclusions. Redeploy the latest commit with root `Dockerfile`; no credential changes are needed for this compile error.

**`PHASE0_EXECUTION_FAILED`:** that comes from the old operator-VC image, not the combined application. There is now only one deployment Dockerfile: root `Dockerfile`. Alternate image paths, split-service YAML and unused startup scripts were removed at your request; native source/tests remain. On your existing Render service select latest active-branch commit, Dockerfile Path **`Dockerfile`**, repository-root context, no Docker Command override, `/health` and disk `/var/data`. If a stale image persists, clear build cache/redeploy. Expect `web-build` / `bot-build` stages and `APPLICATION_STARTING: combined bot + WebApp`, not the Python operator image. This does not diagnose or reset native ownership records.

Your supplied origin is **`https://multi-musicbot.onrender.com`** and BotFather's named Mini App **`room`** should use **`https://multi-musicbot.onrender.com/room`**. The endpoint has not been verified from this workspace. Required bot/API credentials, Mongo/Redis and signing secret are unchanged; see the environment table above. Manual services need their own `ROOM_JWT_SECRET` (Blueprint generates it). `DEPLOY_CONFIG_INVALID` lists invalid field names without values; `PUBLIC_BUILD_CONFIG_INVALID` describes public build inputs. Changing public URL/username requires a rebuild.

### Gateway privacy defaults

The combined gateway sets `Referrer-Policy: no-referrer` and `X-Content-Type-Options: nosniff`, suppresses upstream implementation headers and prevents proxy storage/caching. Room and media/preview/avatar responses are marked `private, no-store`; streaming and WebSocket configuration is retained. This reduces accidental referrer/cache exposure but does **not** remove inherited token-in-URL transport, protect upstream log output or verify real proxy/browser behavior. Existing authenticated room links must still be kept private.

### Dashboard UI

The WebApp home page now includes a searchable 11-command Telegram toolkit and expandable troubleshooting, alongside a responsive dark workspace, Telegram bot entry, room entry for the existing 2D/3D player, setup instructions and a clone-management empty state. Only the validated public bot username is used for the external Telegram link. The overview contains no account counts, live-playback claims or credentials. Clone registration/start/stop/settings remain **not connected** and their connect control is disabled; this is not an authenticated owner dashboard. Open group rooms using their signed Telegram links, not the generic home-page link alone. Command search is local-only, never executes playback, and lists commands checked against bot source. Permissions and group prefixes are enforced by the actual bot, not this guide. Original Playeon attribution remains visible.

## Direct Playeon personal-test copy

At your request, [vendor/playeon](vendor/playeon/README.md) now contains the actual **Playeon** source for **personal, non-commercial evaluation**, isolated from MultiMusicBot. **Original author: Sushi <contact@xysushi.in> / Playeon Project.** Original branding, credits and [license](vendor/playeon/LICENSE) are preserved; this is not original MultiMusicBot implementation. Commercial/monetized use requires the copyright holder's written permission. [UPSTREAM.json](vendor/playeon/UPSTREAM.json) records upstream commit `6ec6097bc7f5db19583618c226a5e4c410b90cee`, original file hashes and explicit local patches.

Local evaluation patches fix the bot privacy-command syntax, replace build-time Google Fonts downloads with system fonts, update Next.js/eslint-config-next together to 16.4.6, and apply non-force dependency audit fixes. Bot typecheck and WebApp production build pass; both component audits report zero known vulnerabilities at this checkpoint. Web lint still fails (4 errors / 11 warnings); production readiness/live playback is **not** established.

```sh
npm --prefix vendor/playeon/playeon-bot ci --ignore-scripts
npm --prefix vendor/playeon/playeon-web ci --ignore-scripts
npm --prefix vendor/playeon/playeon-bot run typecheck
# Set your own NEXT_PUBLIC_ROOM_WS_URL before building; see below.
npm --prefix vendor/playeon/playeon-web run build
```

For a live **private test**, separately provision MongoDB, Redis, FFmpeg/yt-dlp and a dedicated test bot/group. Copy the two component `.env.example` files to `.env` locally and fill them through a secure editor/secret store; never share their contents here. Use the actual component templates/code rather than assuming upstream README variable names are exact. Set `WEB_PUBLIC_URL`, `ROOM_PUBLIC_URL`, `BOT_USERNAME`, a fresh `ROOM_JWT_SECRET`, and the web component's `NEXT_PUBLIC_ROOM_WS_URL` to **your own** origins (no trailing `/ws` on that HTTP(S) origin). Configure required Telegram/database values on both sides. `NEXT_PUBLIC_*` values are public and build-time: rebuild after changing them; never put secrets there. Keep `DEV_MODE` unset and use `NODE_ENV=production`; development mode has authorization bypasses. Do not use upstream public-host defaults or broad public DB access to work around configuration.

Then run the bot and web in separate terminals using `npm --prefix vendor/playeon/playeon-bot start` and `npm --prefix vendor/playeon/playeon-web start`. This is a setup guide, **not evidence a live session works**: no credentials/databases/network playback were used here. Do not run upstream `deploy.sh` blindly; hosting/security/termination behavior still needs review. Media must be authorized; no private cookies or access-control bypasses. Original Playeon is a browser lounge and is **not wired into this platform's Python VC path or owner mode setting**. Its rooms do not inherit our lease/tenant safety. The separate MultiMusicBot operator source remains for local development; the sole `Dockerfile` starts the combined copy. Do not deploy this evaluation copy as a public multi-tenant service.

## What “cloning a bot” means

A clone is a separately registered Telegram bot using this platform's shared runtime—not a copied Telegram account, copied session or automatically created BotFather bot.

The intended onboarding flow is:

1. Create a bot through **@BotFather** and register it through an authenticated, private platform flow.
2. Validate the token and ownership; reject duplicate registrations and enforce owner limits.
3. Encrypt the token at rest and provision a tenant-scoped configuration and worker grant.
4. Choose a profile/template, enabled modules, permissions and queue limits.
5. Start an independent worker; show readiness, permissions and assistant availability before accepting playback.
6. Manage the clone through Telegram: settings, diagnostics, stop, restart and deletion.

**This flow is a target, not implemented onboarding.** Never paste bot tokens, encryption keys or assistant sessions into issues, logs or this chat. Bot tokens must never appear in callback data, URLs, audit events or screenshots.

## Implementation boundary

| Area | Present in this checkout | Still required |
|---|---|---|
| Control plane | Configuration and encrypted-secret repository foundations | Telegraf registration, owner authentication, menus and controller wiring |
| Clone runtime | Grant-authenticated registry and operator supervisor; playback entrypoint | Complete lifecycle supervisor, readiness, crash reconciliation and restart policy |
| Playback | One-track Python children; correlated events; persisted queue controls; guarded leases and renewal | Real Telegram validation and complete failure acceptance |
| Recovery | Upcoming-track metadata preservation; uncertain-cleanup quarantine | Trusted native cleanup/release reconciliation and real persistence/crash acceptance |
| Audit | Safe playback-event sink; atomic ownership outbox/relay and terminal queue receipts/operator relay | Real Mongo verification, complete runner audit relay and full transition coverage |
| Telegram UI | Videl0 emoji catalogue, safe renderers, shared message templates | Wiring into future Telegram handlers and eligibility verification |
| Web, billing, plugins, lounge | Product scope in existing docs | Deferred; no functioning dashboard or subscription service |

See [Phase 0 acceptance](docs/PHASE_0_ACCEPTANCE.md), [master roadmap](docs/MASTER_ROADMAP.md) and [architecture](docs/ARCHITECTURE.md) for evidence and release gates. No Phase 1 readiness is implied.

## Architecture

The expanded [architecture audit and target mapping](docs/ARCHITECTURE.md#10-current-repository-audit-and-target-mapping-2026-11-15) maps existing files to the clone platform, specifies all settings application boundaries and lists required Mongo models, indexes and migrations. No voice files were relocated to match a proposed tree.

```text
Telegram users / group administrators
                 │
                 ▼
TypeScript + Telegraf control plane             [planned integration]
  owner authentication · clone registration · settings · lifecycle
                 │
                 ▼
Independent TypeScript bot workers             [partial]
  tenant-scoped commands · authoritative queue · lease fencing
                 │ private framed IPC
                 ▼
Python + PyTgCalls voice child                  [implemented, offline tested]
  one track per child · native events · bounded cleanup
                 │
                 ▼
Telegram group voice chat                      [live validation pending]

MongoDB: encrypted credentials · queues · assistant leases · workers · audit
Shared bot-ui: semantic icons · HTML escaping · Unicode fallback · templates
```

### Non-negotiable isolation rules

- Derive tenant ownership from trusted registration, not incoming callback fields.
- Scope repositories and queue mutations to the bot and chat; use revision-based CAS.
- Acquire an assistant lease before starting playback. Fence messages by session, generation and request identity.
- Never start the next voice child before the previous child is reaped.
- Release an assistant only after confirmed native cleanup; uncertain cleanup quarantines ownership.
- Preserve upcoming metadata on recovery without blindly replaying an interrupted start.
- Restrict local media to an operator-provisioned allowlist. No arbitrary tenant paths or URLs.

Voice shutdown/close now share one cleanup operation per child, preventing concurrent callers from disrupting leave acknowledgement or repeating a completed close. Local subprocess tests cover a reaped same-group descendant and SIGKILL escalation for a SIGTERM-resistant child; forced immediate-child termination still retains the assistant lease. After immediate-child reap, cleanup now observes original-group disappearance for up to two seconds; only ESRCH proves absence, while signal/probe errors and deadline exhaustion remain uncertain. Close completion alone is not clean-release evidence. These are transport/OS checks, not proof of Telegram/native or escaped-descendant cleanup. Global crash safety still requires the remaining acceptance work.

## Repository layout

The current layout stays buildable. Empty placeholder services are not treated as completed features.

```text
Multi-MusicBot/
├── apps/
│   ├── bot-runtime/          # Playback runner, Python transport and execution config
│   └── voice-engine/        # Python native adapter, IPC, deadline and session helpers
├── packages/
│   ├── bot-ui/              # Shared Telegram presentation API
│   │   ├── custom-emojis/   # Generated Videl0 IDs, aliases and Unicode fallbacks
│   │   └── index.ts         # Surface-aware icons, buttons and message templates
│   ├── config/              # Validated environment configuration
│   ├── database/            # Scoped secrets, queue, lease and worker repositories
│   ├── observability/       # Structured safe audit sink
│   ├── queue/               # Authoritative queue transitions
│   ├── security/            # Authenticated credential encryption
│   └── shared/              # Strict cross-process contracts
├── scripts/                 # Operator playback and compatibility/session tools
├── tests/
│   ├── unit/                # TypeScript behavior and transport tests
│   ├── integration/         # Opt-in real Mongo tests
│   └── voice/               # Python runtime and native-adapter tests
├── docs/                    # Existing architecture, scope and acceptance evidence
├── .env.example
├── package.json
└── tsconfig.json
```

### Target module boundaries

As features earn their release gates, grow toward these boundaries rather than creating one service per folder:

| Location | Responsibility |
|---|---|
| `apps/control-plane/src/telegram` | Commands, callbacks, conversations and authorization middleware |
| `apps/control-plane/src/modules` | Authentication, tenants, bot factory, clone manager, profiles, settings, groups and permissions |
| `apps/bot-runtime/src` | Manager, registry, supervisor, lifecycle, isolation, health and recovery |
| `apps/voice-engine/src` | Engine, playback, media/providers, native adapters, assistants and private IPC |
| `packages/contracts` | Versioned IPC, API and event schemas |
| `packages/domain` | Pure bot, clone, music, group and permission rules |
| `packages/bot-ui` | Messages, keyboards, cards, menus, pagination, localization and fallbacks |
| `packages/database` | Models, tenant-scoped repositories, indexes and migrations |
| `packages/bot-templates`, `plugin-sdk` | Validated clone presets and permission-scoped extensions |
| `apps/web`, `apps/realtime-server` | Later dashboard/Mini App and optional synchronized listening |
| `plugins`, `infra` | Later optional features and verified deployment/monitoring assets |

Subscriptions, billing, analytics-pro, video and lounge remain later scope. A future directory move must update imports and tests; this README does not imply those directories or features already exist.

## Videl0 custom emoji system

The full production catalogue from [Videl0](https://github.com/Beasgohan-code/Videl0/blob/6430b1e5e60e0776a7ab519e05cb98c2ca1a2ebf/videl/utils/premium_emojis.py) is extracted as data: **664 aliases, 611 unique IDs**, pinned to commit `6430b1e5e60e0776a7ab519e05cb98c2ca1a2ebf`. Original aliases, pack aliases and supplied Unicode fallbacks are preserved. The extraction does not import or execute upstream Python code, copy its application implementation or download emoji artwork. IDs are strings to avoid JavaScript precision loss. Test-only example IDs are not production icons.

```ts
import {uiMessage, button, emoji} from './packages/bot-ui/index.js';

// Enable only after verifying this sending bot's Telegram eligibility.
const capabilities = {customEmoji: true};
const welcome = uiMessage('welcome', 'Manage your bots from one place.', capabilities);
// Future Telegraf handler: ctx.reply(welcome.text, {parse_mode: welcome.parse_mode})
const play = button('music', 'Play', 'play', capabilities);
const callbackToast = emoji('check', capabilities, 'plain');
```

All current shared templates—welcome, fleet, settings, now-playing, queue and error—use this layer. **No running Telegram UI exists yet to migrate.** New bot-facing UI should use semantic catalogue aliases instead of embedding numeric IDs in handlers.

- HTML messages/captions can use `<tg-emoji>` when the sending bot is eligible.
- Default rendering is Unicode until that capability is verified; a user's Premium subscription alone is not proof of bot eligibility.
- Button labels and callback toasts always use Unicode, not HTML tags. Native custom button icon support is not implemented here.
- Dynamic tenant text is HTML-escaped. Technical IPC, database errors and audit records remain undecorated.
- Telegram rendering and availability of every upstream ID remain unverified live.

To regenerate from a checkout of the **pinned** upstream revision:

```bash
python3 scripts/extract-videl-emojis.py /path/to/Videl0
```

## Local development

Requirements: Node.js 22+, npm, Python 3.10+ (tested here with 3.11). Native playback additionally requires FFmpeg, compatible native libraries, a permitted Telegram assistant account, a test group with an existing voice chat and network access.

```bash
npm ci
npm run check

# Optional: test real Mongo repositories against a disposable test target.
# The suite creates and drops a random music_test_* database.
TEST_MONGODB_URI='mongodb://...' npm run test:integration
```

Configuration keys are in [.env.example](.env.example). Scripts do **not** automatically load dotenv files. Provision values through a local shell or deployment secret store. Keep Mongo private and provision the encryption key separately from stored ciphertext.

### Python compatibility

Use an isolated Kurigram environment for the current PyTgCalls baseline; do not install both namespace providers together. The evaluated Wzgram version failed the PyTgCalls import compatibility probe, so it is not the selected voice client.

```bash
python3 -m venv .venv-kurigram
.venv-kurigram/bin/pip install -r apps/voice-engine/requirements-kurigram.lock.txt
.venv-kurigram/bin/python -m unittest discover -s tests/voice -v
```

Dependency construction tests do not establish audible playback. See the existing acceptance document for session-generation and compatibility commands.

### Operator-only playback prototype

With a provisioned enabled assistant record, Mongo service, trusted media fixtures and local credentials:

```bash
npm run phase0 -- --enqueue fixture-a --enqueue fixture-b
```

Required execution bindings include `WORKER_GRANT`, `VOICE_BOT_ID`, `VOICE_CHAT_ID`, `VOICE_ASSISTANT_ID`, `VOICE_MEDIA_ROOT`, `VOICE_MEDIA_HANDLES`, Mongo settings and assistant credentials. See `apps/bot-runtime/execution-config.ts`. The runner assigns child session/generation/deadline values. It does not create accounts, authorize a user interactively or create a group call.

`--recover` preserves upcoming metadata; it does **not** clear assistant quarantine or prove native cleanup. This entrypoint now authenticates a provisioned worker grant, claims the fixed bot slot, heartbeats ownership and drains the runner before reporting shutdown. Provision matching `bots`, `worker_grants` (SHA-256 token hash only) and a stopped `workers` slot with generation 0 through a trusted operator. No public provisioning endpoint exists. Heartbeat loss aborts work promptly; the supervisor waits for runtime drain and the exact outstanding heartbeat/relay promise before persisting conservative quarantine. A timeout is not cancellation, and a late heartbeat cannot restore readiness. Finish persistence is also awaited without retry. A never-settling operation deliberately holds execution pending rather than falsely finishing the holder; bounded host escalation remains unfinished. No automatic restart or expiry takeover is enabled. It is still not an approved concurrent clone fleet.

### VC / WebApp preference (partial, operator-only)

The required owner choice is **`vc`** (Telegram group voice chat) or **`webapp`** (independent browser player). Existing bots without a preference default to VC. The desired preference is stored on the existing owner-scoped `bots` document with a compare-and-swap revision. There is **no WebApp playback backend or authenticated owner menu yet**. Selecting WebApp blocks the operator VC runner before queue/assistant access; it does not enable browser playback or fall back to VC.

A trusted database operator can inspect/request a preference, after independently verifying `OWNER_ID` and the existing `VOICE_BOT_ID` ownership. Database access authorizes this tool; setting `OWNER_ID` is **not Telegram authentication**. Environment also requires `MONGODB_URI` and `MONGODB_DB`:

```sh
npm run phase0:mode                       # read desired mode/revision
npm run phase0:mode -- webapp 0            # request WebApp if current revision is 0
npm run phase0:mode -- vc 1                # new desired revision; not an ownership reset
# Compiled container equivalent for inspection:
# node dist/scripts/playback-mode.js
```

Use the **actual returned revision**, not the example numbers, for each request. A stale/concurrent request conflicts, suspended or mismatched-owner bots are denied, and ambiguous network writes must be inspected before retry. The tool never upserts a bot, stores a WebApp URL, clears quarantine, releases assistants or creates accounts. It reports `status: "unapplied"`: saving desired state is not a correlated runtime acknowledgement. This is a single-setting desired preference, not complete configuration history or desired/applied settings delivery.

Mode admission is a **startup snapshot**. Changing it does not stop an active VC, move its queue to browsers, or authorize an assistant release. A future start reads the new choice; changes after that read affect a later start. Stop/drain/reconcile separately before any deployment-mode transition; existing quarantined-worker rules still apply. Native-call acceptance and authenticated WebApp/media/session/permission delivery remain gated. The eventual WebApp will be independently implemented; no Playeon code, assets or branding were copied.

### Ownership maintenance (trusted operators only)

`npm run phase0:maintain` uses only `MONGODB_URI`, `MONGODB_DB` and `VOICE_BOT_ID`. Database credentials authorize this restricted local tool; it is not a tenant API. It archives/acknowledges at most 100 pending terminal receipts for that bot, drains pending ownership audit events, scans at most 100 expired workers and 100 expired assistants, quarantines matching holders and drains ownership events again. Run further batches if needed. Output contains counts, never credentials or raw database errors.

The tool **does not confirm cleanup, free an assistant or restart a worker**. Expiry is not proof that a remote native process is gone. Malformed events and failed archive writes remain pending. Ownership mutations stop when 100 pending events fill a document, rather than losing audit history. During operator playback the supervisor also relays ownership events on heartbeat and finish. Terminal archives use tenant+chat+receipt-revision identity; acknowledgement increments queue revision so a stale queue replacement cannot resurrect receipts. Concurrent queue changes may return a conflict: rerun a bounded batch from a fresh read, never replay playback. Prefer maintenance while playback is drained to avoid interrupting an active CAS. There is no independently deployed background maintenance scheduler yet. Pending journals still fail closed at 100 if maintenance is not run; never clear them manually.

## Deployment and release gates

Render deployment templates for the personal browser-path test are provided above, pending actual image execution and controlled measurements of CPU, memory, startup, playback and cleanup. Python voice still requires a long-running process host; a serverless web deployment is not a replacement. The Blueprint does not certify the native VC path or production readiness.

### Single deployment policy

Only root `Dockerfile` and root `render.yaml` are supported deployment entrypoints. The old VC-specific image, compatibility image and split-service images/YAML/startup scripts are removed; do not select an old Dockerfile path from historical instructions. Python/native voice and operator-runner source remain available through the local commands above. Their real Telegram/native cleanup and integration gates remain unfinished; keeping source is not a deployment-readiness claim.

Before a private alpha: finish abandoned-lease reconciliation, cancellation/late-settlement handling, atomic transition auditing, authenticated controller lifecycle and restart policies; pass real Mongo failure scenarios, actual Telegram queue/recovery/session-release tests and controlled Render resource tests.

## Security and references

Report security issues privately to the repository maintainer; do not include raw credentials. Videl0 is the emoji-data reference, not a claim of inherited functionality or a blanket license grant for its code or artwork. Review upstream and emoji-pack permissions before redistribution of artwork. No application code or assets from that repository were vendored for this UI layer.
