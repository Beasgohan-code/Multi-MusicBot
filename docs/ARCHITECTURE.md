# Architecture specification

Current deployment source of truth: **only root `Dockerfile`** with root `render.yaml`. Alternate Dockerfiles/split deployment were removed at the user's request. Older filename references in historical checkpoints below are not current deployment instructions.

Status: target architecture with a partially implemented Phase 0 prototype; implementation audit and safety gates are recorded below. This specification and PHASE_0_ACCEPTANCE.md supersede conflicting voice-adapter preferences in earlier planning notes. Repository: Beasgohan-code/Multi-MusicBot; no new repository is needed.

See [MASTER_ROADMAP.md](MASTER_ROADMAP.md) for the full A–Q scope and staged acceptance gates.

## 1. Decisions

- TypeScript/Node.js (currently tested on 22; validate 24 before adopting it) and Telegraf for controller, worker bot command handling, moderation, and authoritative queue orchestration.
- MongoDB Atlas for durable tenant state. Official driver, bounded connection pool, versioned schema/index migrations.
- FFmpeg for media processing. Use permitted local audio for the first voice experiment, not source extraction.
- Render paid Docker background worker is the target candidate; actual voice connectivity and sizing remain unproven.
- Python/PyTgCalls is the initial voice direction under the latest master blueprint. Isolated tests selected Kurigram 2.2.26 / PyTgCalls 2.3.3 / ntgcalls 2.2.5; Wzgram 3.1.7 failed compatibility. Select one MTProto distribution per assistant runtime. Installed baseline versions are pinned; live/Render validation remains pending. The earlier Node-first experiment is no longer the primary plan; no Node-native voice bridge is used.
- One active call per assistant initially, one initial assistant, explicit busy response. Assistant allocation is required in the first music release, not postponed until scale-out.
- Main bot and worker bots share moderation/music modules; main bot additionally exposes private platform controls. Tenant owners do not inherit group-admin authority.
- Target onboarding supports multiple independent bots per owner within persisted plan limits. Keep initial rollout invite-only and capacity-limited by measurements; do not encode one bot per owner as a permanent unique index. Billing/web remain later gates, not omitted platform systems.

## 2. Runtime boundaries

```text
Telegram Bot API
  ├── controller identity
  └── registered worker identities
             │ long polling: one consumer/token
Node process: controller + runtime supervisor + permission policies
             + moderation + durable jobs + queue authority
       │                               │
MongoDB Atlas                 bounded private IPC
                               voice child process
                               assistant MTProto client
                               call transport + FFmpeg
```

Both processes run in one container initially. This provides native voice crash containment, not hard tenant CPU/memory isolation. A top-level supervisor forwards signals and reaps children; essential process failure must yield a bounded restart or a nonzero container exit, never an orphaned half-running deployment. Music health and moderation health are distinct. A voice-only failure must not trigger a blind restart of every bot.

The voice child holds no worker bot tokens and does not consume Bot API updates. It receives only the assistant session required for its configured slot; no secrets in command-line arguments. Never start GramJS and Kurigram simultaneously against the same assistant as competing engine owners.

## 3. Module ownership

| Area | Owns | Must not own |
|---|---|---|
| controller | registration, My Bots, credentials rotation, lifecycle intent | arbitrary group sanctions |
| bot-runtime | Telegraf instances, per-bot error containment, desired/observed state | duplicate pollers |
| permissions | platform owner, tenant owner/co-manager, group admin, DJ, member checks | role inference from callback payloads |
| moderation | rules, notes, greetings, warnings, sanctions, durable expiry | global bans without explicit platform scope |
| queue | per-bot+group serialized mutations, revisions, playback intents, snapshots | native audio stream state |
| voice adapter | assistant readiness, observed calls, transport acknowledgements | independent authoritative queues |
| assistant broker | fenced lease allocation, capacity, stale-runtime reconciliation | unlimited call promises |
| media | bounded source resolution, local trusted handles, FFmpeg presets | arbitrary shell execution |
| database | tenant-scoped repositories, indexes/migrations | trusting submitted ownerId as authority |

## 4. Voice adapter contract v1

Use versioned JSON messages over a Unix socket or framed stdin/stdout. Choose one framing implementation during the spike; cap frame size and apply backpressure/timeouts. Logs go to stderr, not protocol stdout. No public voice endpoint.

Request fields: protocolVersion, requestId, botId, chatId, sessionId, assistantLeaseGeneration, expectedRevision, operation, validated payload. Supported first-spike operations: health, prepare/join, start-local-media, pause, resume, switch-local-media, stop, leave, reconcile. Commands refer to allowlisted media handles, not arbitrary filesystem paths or remote URLs.

Event fields: protocolVersion, eventId, requestId when applicable, sessionId, leaseGeneration, sessionRevision, eventType, sanitized result/error. Events: accepted, playback_started, paused, resumed, media_ended, left, failed, disconnected, heartbeat.

Accepted means queued, not audible. Mark a track playing only after engine start confirmation; verify audibility with a human in the smoke test. Drop old generations and duplicate events. Define idempotency per operation/session; use reconciliation for uncertain outcomes rather than replaying a non-idempotent skip. Bound retries and stop processing after lease loss. Lease fencing must reach the active adapter command validator; a DB expiry alone cannot stop a stale native stream.

## 5. State and failure semantics

- Worker lifecycle: registered → starting → running → stopping → stopped; error/suspended/deleting are explicit. Runtime state never replaces persisted operator intent.
- Playback: idle → preparing → playing/paused → ending → idle; failed/interrupted preserve safe diagnostics and metadata.
- Serialize group actions by botId+chatId, with persisted revisions and capacity checks. Only one hosted music-controller binding per group.
- Write command intent before executing external work. Store outcome and deduplicate retries. Do not claim atomic transactions across Telegram, MongoDB and FFmpeg.
- On host restart: reconcile assistants and leases, mark interrupted streams, offer upcoming snapshots. No automatic replay of the interrupted track. Explicit admin restoration after fresh playback.
- Brief network reconnect may reconcile the same live session within a bounded window; uncertain/stale sessions are stopped. This differs from host-restart recovery.
- Moderation expiry jobs check sanction version; an old unmute job must not undo a newer mute. TTL is cleanup, not a scheduler.
- No worker hibernation while moderation is enabled. Idle voice disconnect is separate from stopping a bot poller.

## 6. Database boundaries

Canonical initial collections follow PLAN.md and the reconciliation mapping: owners, bots, groups, group_bindings, djs, warnings, notes, playlists, plays, assistants, call_leases, jobs, audit_events; music_sessions, music_queues, queue_snapshots and music_commands are added with core music.

Separate bot_secrets/assistant_secrets from ordinary settings before tenant onboarding. Store ciphertext, nonce, auth tag and key version; encryption key only in deployment secrets. Secret repositories are operator/runtime-only and never serialized into dashboard responses. This refines earlier inline encrypted-token sketches.

Use botId as mandatory tenant partition key on tenant-owned records; ownerId is additional ownership metadata, not an alternative tenant boundary. IDs stored consistently as strings. Unique bot identity, group binding, per-tenant names and assistant slot leases; index query predicates and retention dates. Use schema validators and migration versions. Control document sizes and playlist lengths.

Ownership transfer/config import/export are deferred: design confirmation by both parties, snapshot/version checks, transaction boundaries on a compatible deployment, and post-transfer authorization invalidation before enabling them. Exports never contain credentials. Cross-clone library sharing is explicit opt-in, not the default.

## 7. Roles and onboarding safeguards

Platform operator manages infrastructure and suspensions. Tenant owner manages their bot. Co-manager permissions are explicit and exclude credential/ownership operations by default. Group admins authorize group configuration/moderation. DJs control permitted music operations only. Members request tracks subject to group settings; guests receive no implicit access.

Worker registration attaches an existing BotFather identity; it does not create a Telegram identity. Validate with getMe, reject duplicates/controller token, detect existing webhook and require explicit migration consent. Changing display branding is subject to supported Telegram APIs; username ownership/changes remain a BotFather action, not a promised runtime feature.

Local Phase 0 uses environment secrets and local session login, never a chat-submitted OTP/password. Hosted token submission later needs disclosure that bot chats are not end-to-end encrypted, best-effort deletion, redacted logs and encrypted storage. No raw-secret operator commands.

## 8. Repository layout

Use an incremental monorepo, creating directories only when functional code exists:

- apps/control-plane/src — private platform commands, authentication, bot factory, clone manager and settings; create modules when executable code exists.
- apps/bot-runtime — lifecycle, polling, shared moderation/music handlers.
- apps/voice-engine — existing Python/PyTgCalls implementation and private IPC; do not relocate merely to match a tree.
- packages/config, shared, database, permissions, security, queue, observability — extracted modules with real consumers/tests, not empty scaffolds.
- tests/unit, integration, voice — contract/policy tests and opt-in real Telegram smoke tests.
- infrastructure and docs — deployment/protocol/runbooks as needed.

Keep the current npm lockfile/build; adopt workspace packaging only when real separately built packages justify it. A monorepo is not a reason to add a framework or distributed queue before the first successful call. First-party plugins must have validated config, handlers, permissions, persistence and tests. No tenant-supplied executable plugin code.

## 9. Release order

Phase 0 voice/protocol feasibility → controller registration → clone lifecycle → minimum moderation → core music with allocation/recovery → expanded music → hardening. Owner controls, logs, permission tests and unit tests ship alongside their features, not only in a final phase. Backups, ownership transfer, scheduling, billing, public registration and web remain separately gated enhancements.

References are architectural inputs only. See VIDEL0_RECONCILIATION.md for inspected source evidence and feature mapping. Verify reuse permission and dependencies before extraction. Nothing here asserts production health, proven Render networking, or a measured bot/call capacity.


## 10. Current repository audit and target mapping (2026-11-15)

This is the implementation map, not a claim that the target services already run. Preserve current imports and executable voice paths until a tested refactor provides a functional benefit.

| Existing files | Target ownership | Verified / missing |
|---|---|---|
| `apps/bot-runtime/{playback-runner,queue-events}.ts`, `packages/queue/state.ts` | Runtime playback coordinator + authoritative TS queue domain | Local tests cover controls, end/skip races, recovery metadata; no complete crash-safe supervisor |
| `apps/bot-runtime/{voice-process,python-child}.ts`, `packages/shared/protocol.ts` | Runtime transport + future `contracts/ipc` | Versioned framed private IPC, bounded single-flight commands; no public voice API |
| `apps/voice-engine/{server,runtime,native_adapter,lease_deadline,protocol}.py` | Python execution/adapters/IPC | Offline adapter/runtime/deadline tests; actual audibility and cleanup remain unverified |
| `packages/database/{queues,leases}.ts` | Scoped repositories + assistant broker persistence | Queue CAS and server-time lease guards; abandoned native holders remain quarantined, not safely reconciled yet |
| `packages/security/vault.ts`, `packages/database/secrets.ts` | Credential security + factory secret storage | Encryption and scoped reads tested; credential storage alone is not bot registration or ownership authentication |
| `packages/database/workers.ts` | Registry persistence used by operator supervisor | Grant-authenticated claim/heartbeat and holder/generation/token-fenced finish; wired to operator playback, not a full controller |
| `packages/bot-ui/{index,custom-emojis/catalog}.ts` | Rich shared presentation | Emoji catalogue, surface policy, escaping and six templates; no live Telegram handler migration |
| `packages/observability/audit.ts` | Safe audit persistence | Whitelisted runner sink remains separate; ownership transitions and terminal queue receipts now have atomic journals/relays |
| `scripts/run-playback.ts` | Restricted Phase 0 operator tool | Connects Mongo + runner + Python; authenticated operator execution guard; not an approved concurrent fleet deployment |
| No implementation yet | Control-plane factory, clone services/settings, permissions, plugins, web and realtime | Required target systems below; do not fill folders with placeholders |

### Safety gate before clone execution

Worker registration authentication is a necessary foundation, not proof that Phase 0 dependencies are safe. Remaining blockers are late-settlement/cancellation of timed-out operations, trusted cleanup/reconciliation after host loss, durable terminal persistence and transition audit, full supervisor exit/restart handling, real Mongo failure testing and real Telegram/Render acceptance. Do not turn on concurrent fleet operation, automated migration/restart or public token onboarding before these are resolved.

Worker grants are operator-provisioned, high-entropy secrets stored as hashes. Renewal authenticates the same grant, bot/owner, holder and generation and checks server-time expiry. Revocation/suspension checks happen before renewal; multi-collection checks still have a race with concurrent revocation. The operator supervisor fails closed on renewal errors and aborts/drains; bounded host cleanup/escalation and full lifecycle policy remain unfinished. Expired or quarantined workers cannot be claimed. Existing active records without `grantHash` fail closed after this change; do not backfill live holders or reset them to stopped without cleanup evidence. `finish(clean)` is trusted-supervisor-only, never a tenant-supplied cleanup assertion.

## 11. Bot factory and clone control model (required target)

The factory attaches an existing BotFather identity using getMe, validates controller/duplicate identity exclusions and webhook migration consent, and selects a versioned configurable template. Token ownership verification is not equivalent to authenticating the submitting platform user. Authentication must produce a trusted actor before any repository operation.

Create registration intent, plan reservation, bot record, initial configuration/history, encrypted secret reference and worker slot within a transaction on a supported Mongo deployment. Unique Telegram bot identity and idempotent request identity prevent double registration. Enforce multiple-bot plan limits through a server-owned entitlement/capacity record updated atomically, never count-then-insert or a client-submitted limit. Telegram verification occurs outside Mongo transactions; failures/retries must release reservations without exposing tokens. No automatic BotFather account creation is promised.

The clone manager owns desired lifecycle/configuration and deployment versions, not native audio state. Lifecycle requests start/stop/restart/deploy persist intent first, with authenticated actor, request ID and expected revision. Workers report observed state with worker generation and intent correlation. Stop/restart waits for queue interruption, native cleanup/reap and poller exit; an uncertain step quarantines the clone/assistant rather than reporting success. Migration drains the old holder before a new holder can claim; DB expiry alone is not migration evidence.

A clone has independent profile, administrators/team memberships, groups, group permissions, music/DJ policies, plugin installations/configuration, assistant assignments, logs, analytics and backup history. Team capabilities are explicit and bot-scoped; team membership does not grant credential export, ownership transfer or Telegram group-admin powers. Every API, callback, job and worker message enforces its own actor/resource scope. Hidden frontend actions are not authorization.

## 12. Settings lifecycle and customization (required target)

Settings are typed, bounded and schema-versioned; unknown fields are rejected. Templates supply validated defaults, not executable tenant code. Separate secret references and entitlements from ordinary editable settings. Apply optimistic revisions and retain actor/change history, excluding secret values.

| Settings module | Examples | Application boundary |
|---|---|---|
| General/identity | Display profile, description, branding | Supported Telegram profile APIs with observed result; unsupported username operations remain BotFather tasks |
| Commands/menus | Command sets, menu behavior | Capability/role-checked Telegram updates; disabled plugin commands removed |
| Music | Playback defaults and allowed sources | TS admission policy + validated Python execution arguments |
| Queue/autoplay | Bounds, fairness, autoplay policy | Authoritative TS queue; never a second Python queue |
| Audio/effects | Quality presets, bounded effects | Capability-checked next-track or explicit safe restart; reject unsupported settings |
| DJs/approval | Roles, request and vote policy | Re-evaluate permissions at action execution |
| Group management | Moderation policy and group overrides | Requires actual Telegram group authority as well as clone access |
| Assistants | Pool eligibility, assignment policy | Broker-controlled assignment; no tenant editing of live lease generations |
| Plugins | Enabled state, validated configuration | Disable prevents command registration and job dispatch/execution |
| Language/timezone | Locale, IANA zone | Shared presentation + timezone-aware scheduling |
| Notifications | Events, destinations, quiet periods | Authorized destinations and bounded delivery jobs |
| Premium entitlements | Plan capabilities and usage limits | Server-owned, not owner-editable flags |
| Security/access | Team roles, allowed actions | Immediate authorization invalidation where possible |
| Runtime/deployment | Approved version, resources, desired state | Operator-approved values; drain/restart lifecycle, not arbitrary shell input |

Persist desired revision and worker-observed applied revision separately. Validate before saving, publish durable application intent/outbox, apply only to the matching clone/generation and acknowledge exact revision. Failure leaves a visible pending/failed state, never a fake applied flag. Classify each change as hot-applicable, next-track, requires restart or operator-only. Rollback creates a new revision; it never rewrites history. The complete lifecycle remains unimplemented beyond existing queue controls and the single desired playback preference described below; that preference is not an applied-settings roundtrip.

## 13. Rich UI and workspace boundaries (required target)

`packages/bot-ui` must own safe formatting, cards, keyboards, menus, pagination, progress and localization once implemented. Extend the existing emoji/surface policy rather than copying presentation into handlers. Target Now Playing cards, queue tables/pages, interactive settings, confirmation/error cards, group/user cards and progress indicators. Dynamic HTML/Markdown must be escaped for the actual parse mode; plain-text fallback must not contain markup. Pagination and mutations use scoped short callback references, reauthorize on every click and reject stale revisions.

Expandable blockquotes/collapsible content, native button icons and Mini App buttons are method/client/capability-dependent: use an explicit capability policy and supported alternatives. Do not copy Python Richgram into TS or assume it changes Telegram's API limits. Message/caption length and UTF-16 entity offsets need tests before richer cards. Current implementation only supplies HTML message templates, Unicode buttons/toasts and emoji rendering; Markdown, tables, collapsible cards, Mini Apps and interactive menus remain missing.

The web is a later application sharing backend use cases, not a second source of business rules:

- **Platform workspace:** overview, fleet, clone creation, deployments, workers, assistant pool, plugins, subscriptions, usage, logs, analytics and platform settings.
- **Clone workspace:** overview, profile, general/music settings, queue/player, groups, DJs, assistants, plugins, analytics, logs, backups, security and deployment.

Every clone route resolves authorized membership and bot scope server-side. Authenticated Mini App init data is verified server-side with replay/age checks. Realtime subscriptions reauthorize tenant/room access; browser state is not playback authority. Neither workspace exists yet; no frontend placeholder action may claim backend success.

## 14. Mongo model/index/migration target

Use one canonical identity per concept; do not duplicate `call_leases` alongside the existing leased `assistants` collection without an explicit migration. Each tenant-owned collection requires bot scope and relevant ownership predicates. Bot identities and actor IDs remain strings. No TTL index releases assistants or workers.

| Model / collection | Required keys and indexes | Current state |
|---|---|---|
| Owners/entitlements/usage | Owner identity; plan/capacity revision; unique owner+period+metric counters | Missing |
| Bots / encrypted secrets | Unique botId; owner+bot lookup; secret refs never public | Secret repository exists; full bot model/registration missing |
| Bot configurations / versions | Unique botId+revision; schema/template versions, desired/applied revision | Missing |
| Deployments / lifecycle intents | botId+requestId unique, botId+createdAt; desired/observed worker generation | Missing |
| Worker grants / workers | Unique token hash / botId; scoped holder+generation+hash updates | Internal repository exists; schema validators/provisioning/migration missing |
| Groups / group bindings | Scoped botId+chatId; explicit platform-wide active binding constraint | Missing |
| Memberships / DJs | Unique botId+userId+resource scope, explicit roles/version | Missing |
| Assistants / assignments | Unique assistantId; active chat exclusivity; assignment botId+assistantId | Leases exist; assignments, account readiness and reconciliation missing |
| Plugin installations | Unique botId+pluginId, validated config/version and enabled state | Missing |
| Queue / playback state | Unique botId+chatId, CAS revision and correlated source | Existing repository; full crash recovery still missing |
| Events / outbox / audit | Scoped event identity; botId+time; delivery/dedup status; safe payload | Runner audit sink plus atomic ownership and terminal journals; bounded operator relays, not full event coverage |
| Backups | botId+backupId, schema/config revision, retention and encrypted storage ref | Missing; exports must exclude credentials and active leases |
| Usage / analytics aggregates | Scoped metric+period keys, idempotent settlement source IDs | Missing |

Implement validators and named idempotent migrations with schema versions, preflight duplicate detection and safe failure, not silent destructive repairs. Multi-document registration/config/outbox changes require transactions and a supported replica set. Integration tests must verify indexes, validators, races, isolation and rollback against real Mongo. Test doubles alone do not satisfy that gate. Backup restoration validates/imports a new configuration revision, rechecks current entitlements/plugin permissions and never restores active native ownership.

## 15. Incremental delivery policy

Finish Phase 0 safety dependencies first. Then prioritize authenticated factory registration and desired/observed clone lifecycle with multiple-bot quota enforcement, encrypted credentials and versioned template configuration. Next make one real setting round-trip from authorized control action to persisted revision to worker application/acknowledgement. Expand settings/UI/workspaces vertically with behavior tests, not empty directory scaffolds. Plugin disable must be enforced both when registering commands and immediately before executing any queued job. Dashboard, billing and realtime remain gated but explicit parts of the target. Keep every safety/authorization test alongside the feature and update existing acceptance evidence after each increment.

### Implementation update: supervisor and quarantine reconciliation (2026-11-15)

`apps/bot-runtime/supervisor.ts` now guards `scripts/run-playback.ts`: authenticated registry claim precedes queue initialization/playback, expected bot scope is checked, bounded heartbeats run during execution and heartbeat loss aborts the runner. Work must finish cleanup before worker finish; uncertainty or renewal loss quarantines rather than auto-restarts. Raw grants enter only through `WORKER_GRANT`, not IPC/audit or arguments. The runtime holder ID is the registered worker ID. Bot records, grants and stopped slots still require trusted operator provisioning. Registry `ready` here represents the execution guard, not verified Telegram/assistant readiness.

`packages/database/reconciliation.ts` adds operator-internal exact-observation reconciliation methods for expired workers and assistants. Worker state becomes quarantined. Assistants retain state `leased` and all ownership/chat fields, gaining `cleanupStatus=quarantined`, so active-chat exclusivity is preserved. Mutations match bot/holder/generation and server-side expiry. A whitelisted abandonment event is appended atomically to `ownershipOutbox` in the same document. The pending-event bound is 100; overflow fails closed. Events are not a general-purpose metadata/error-string sink.

This is **quarantine reconciliation only**, not complete cleanup/release reconciliation. Bounded operator scanning and ownership/terminal relays now exist; there is no deployed scheduler, trusted remote-host cleanup attestation, complete transition audit or unquarantine endpoint. The operator must not edit quarantined records to idle/stopped. Existing trusted in-process release remains contingent on native cleanup. Late-heartbeat success cannot undo the supervisor's conservative lost-ownership decision; late Mongo/queue operations and drain deadlines still need broader treatment. No onboarded clone or automatic takeover is enabled by this increment.

### Ownership audit delivery and bounded maintenance increment (2026-11-15)

`packages/database/ownership-events.ts` supplies whitelisted aggregation stages for worker claim/heartbeat/finish and assistant acquire/renew/release. Each event is appended inside the same single-document ownership update. Generation is recorded after acquisition increments; release captures tenant/holder scope before clearing live fields. Each mutation checks the 100-event pending bound. Full outboxes fail closed, including release; they are never silently truncated. Normal events use Mongo `$$NOW`; quarantine event creation time is local diagnostic time, while expiry/quarantine eligibility remains server-time guarded.

`ownership-outbox.ts` archives to `ownership_events` with a unique eventId before acknowledging removal from the source. Events keep bot scope after release; acknowledgement matches the source document and exact event ID. Crash after archive/before ack can replay through idempotent upsert. Unknown fields/types and cross-tenant events are rejected, and archive/ack errors propagate. No arbitrary exception payloads, secret refs, tokens or grant hashes enter these events. This closes the atomic ownership-event gap for the currently implemented repository operations, not the separate queue-terminal persistence gap.

`AbandonedOwnership.scan(botId,limit)` is bounded and projects only identifiers/generations before exact CAS quarantine. `scripts/maintain-ownership.ts` exposes a trusted-operator batch using database credentials and a fixed bot binding; it is not a public API and has no release/reset behavior. Supervisor heartbeat/finish paths also relay events. No standalone deployed scheduler is claimed. Host-native cleanup proof, safe unquarantine, full late-operation settlement and live failure acceptance remain open; clone onboarding stays disabled.


### Late native-shutdown settlement contract

A runner cleanup deadline is a failure boundary, not proof that teardown was cancelled. After a shutdown timeout/rejection the runner blocks reuse and observes the underlying shutdown promise to settlement before finishing its run. The supervisor therefore cannot record worker finish merely because Promise.race timed out. Late clean teardown remains conservatively leased/quarantined, not automatically reused. An indefinitely unresolved shutdown intentionally holds the run pending. Other late database mutations, host-level cleanup evidence and bounded native escalation remain separate unfinished work.

### Late acquisition settlement contract

Before a voice child exists, a timed-out acquire must remain attached to its original holder until its promise settles. The runner now captures any known late generation and compensates through the existing exact-holder/generation release; no late result may start playback or replay the request. This is cleanup of a newly acquired **unused** slot, not reuse of an uncertain native session. A rejected/unknown database outcome has no trustworthy generation to release and remains for reconciliation. Failure to compensate leaves the runner blocked, and metadata recovery cannot bypass it. Acquisition that never settles holds the run pending. This supersedes the earlier missing late-acquire handling; renewal, queue/release settlement and native host-crash recovery remain separate gaps.

### Late renewal settlement contract

Failed/timed-out DB lease renewal now blocks the runner and stops native playback before any interruption persistence, without waiting for the underlying renewal promise. The runner retains that exact promise and awaits settlement before release or run completion, even if native cleanup or queue persistence fails. A single memoized shutdown attempt prevents duplicate cleanup calls across these paths. A late DB result never extends the child or restarts playback. Clean teardown plus original holder/generation guards remain mandatory for release; uncertain cleanup stays leased. Concurrent completion is not applied when DB renewal fails, while timely valid renewal still allows exactly one completion. Indefinitely pending renewal intentionally prevents holder finish; late queue/release operations and host-level bounded escalation remain separate gaps.

### Late queue/release settlement increment

Runner retains exact outstanding queue mutations and cleanup release promises beyond their deadlines. Native teardown precedes draining late queue writes; guarded lease release and holder completion wait for settlement, without retries or late success audit. Recovery excludes concurrent run/recovery. Timeout blocks this runner; a late begin/completion may still persist and requires explicit recovery, not replay. Never-settling operations deliberately retain the holder. Durable terminal journaling, host-crash cleanup and real Telegram/Mongo/Render acceptance remain separate gates. Playeon lounge ideas and restrictive licensing are recorded in SOURCE_COMPARISON.md; onboarding and lounge implementation remain gated.

### Terminal acknowledgement truthfulness

A correlated native terminal event alone no longer authorizes a successful runner result or completion/advancement audits. The source-bound queue CAS must report that it applied. If skip, stop, recovery or interruption supersedes the source before persistence, the runner fails closed with `TERMINAL_NOT_APPLIED`, reaps the child, performs exact guarded release only after cleanup, and remains blocked. This is conservative rejection, not reconciliation or a durable terminal journal. Normal successful CAS retries remain bounded and duplicate events do not advance twice. Durable receipt/outbox journaling and real process-crash acceptance remain unfinished; onboarding stays disabled.

### Atomic terminal receipts (bounded first increment)

`QueueState.terminalReceipts` now records each accepted `ended` or `disconnected` transition in the **same queue replacement/CAS** as advancement or interruption. Each receipt contains only outcome type, whitelisted source session/request/generation, track ID and committed queue revision; bot/chat scope is inherited from the enclosing document. There is no separate write between queue mutation and receipt persistence. A rejected/ambiguous acknowledgement does not authorize replay or success: a later scoped read can inspect the committed receipt. These are queue-transition receipts, not proof of native teardown or assistant reuse safety; runner teardown/release gates remain unchanged.

New documents start with an empty journal; legacy absent fields initialize on the next terminal transition, without fabricating past receipts. Recovery and stop retain receipts. Duplicate interruption is rejected. At 100 pending receipts, terminal mutation and new source binding fail closed; evidence is never evicted. The trusted operator relay now archives and acknowledges receipts; without successful maintenance the pending bound still blocks new playback at 100. Do not manually clear records or enable production onboarding around this gate. Archive-before-ack must use tenant scope and queue revision CAS to avoid a concurrent queue replacement resurrecting/deleting receipts.

This closes the receipt gap **for a committed queue transition**, not the crash window before a native event reaches Mongo, the separate runner audit gap, host-crash cleanup, native completion ambiguity, or real Mongo durability/rollback acceptance. Receipt archival is implemented below; conservative reconciliation and real process-crash tests remain required.


### Terminal archive-before-ack relay

`packages/database/terminal-outbox.ts` is wired into `phase0:maintain` as a bounded bot-scoped operator operation. `terminal_events` has a unique botId+chatId+receipt revision index. The immutable receipt content is included in the archive upsert predicate: identity/content collision fails rather than acknowledging mismatched evidence. Only strict minimal receipts are archived; malformed, duplicate-revision and cross-tenant evidence stays pending. No arbitrary metadata/error text is persisted.

Archive and acknowledgement request majority write concern and require acknowledged results; write timeout/unknown outcome never authorizes replay or reported delivery. After archive success, acknowledgement matches bot+chat, observed queue revision and the exact receipt, removes only that receipt revision, and **increments queue revision** atomically. A stale queue replacement therefore cannot resurrect the removed journal. A concurrent writer/relay conflict rejects without claiming delivery; rerun from a fresh read. Archive/ack outages retain evidence and replay uses the same archive identity. The relay does not execute playback, release leases, clear quarantine or assert native cleanup. It is not wired into live heartbeat because changing queue revision concurrently can conservatively interrupt runner CAS; prefer drained operator maintenance until serialized runtime integration is tested. No deployed scheduler or independent worker drain/restart path is claimed.


### Supervisor heartbeat settlement

`AuthenticatedSupervisor` retains the exact registry heartbeat promise, including any wrapper-owned audit relay. The bounded heartbeat race still triggers prompt abort on ownership loss; it does not wait for Mongo before stopping native work. Finalization first drains work/the serialized heartbeat monitor, then observes original heartbeat settlement, then invokes the token/holder/generation-fenced finish. This applies to the initial heartbeat before work as well as later heartbeats, and still applies when work cleanup throws. A late success/rejection never retries heartbeat or restores readiness; loss remains conservative quarantine. Existing awaited claim/finish behavior is unchanged.

An unresolved heartbeat or finish deliberately prevents run completion indefinitely. This is not a proven bounded shutdown, process-group reap guarantee, host cleanup attestation or safe restart path. Trusted host-crash reconciliation, process-group escalation and real Mongo failure acceptance remain required; no onboarding is enabled.


### Single-flight child cleanup and local OS evidence

`VoiceProcess.shutdown()` now memoizes one leave/exit/cleanup result per child; `close()` memoizes one signal/escalation/reap promise. Concurrent shutdown callers no longer cause the second caller to close the first caller's pending leave, and subsequent close calls do not start new signal timers against a completed numeric process-group identity. Cached failure remains failure; existing native-acknowledgement, normal-exit and process-group-disappearance requirements for `clean:true` are unchanged.

Three real Node-subprocess regressions were observed RED before this change. Additional POSIX fixtures verify normal exit after the child reaps its same-group descendant, and the existing two-second SIGKILL path for a child that ignores SIGTERM. PID and process-group probes confirm disappearance in those fixtures. A real `PlaybackRunner` plus a transport subprocess and in-memory queue/leases verifies forced exit remains `clean:false`, raises cleanup uncertainty and never calls assistant release. Fixture acknowledgements are not Telegram/native evidence.

This does not prove bounded cleanup for an unkillable process, descendants escaping the original process group, remote hosts, or actual PyTgCalls/FFmpeg sessions. Host cleanup attestation, process-tree/cgroup policy, conservative reconciliation and live Phase 0 acceptance remain required. No timeout or successful signal alone authorizes reuse.


### Bounded post-reap process-group observation

`process-group.ts` classifies original POSIX group probes as present/gone/unknown. Only `ESRCH` is absence; permission failures, other OS errors, unsupported platforms and invalid/reserved PID identities are unknown. The observer uses a monotonic deadline, a 25ms polling interval capped by the remaining budget and a production budget of two seconds. Unknown fails immediately; persistent presence exhausts the deadline without leaving background probes. This bounds **only post-reap observation**, not immediate-child reap or the whole shutdown.

`VoiceProcess.close()` now awaits that observation after its existing signal/reap sequence and caches it within the single-flight close. `shutdown()` requires that cached absence result as well as the existing leave acknowledgement, normal exit and immediate-child forced-termination rejection. Non-ESRCH signal failures latch uncertainty rather than being silently classified as already reaped. Repeated shutdown/close never re-probe an old numeric group identity or turn earlier uncertainty into success. `close(): Promise<void>` is still resource disposal, not an authorization/cleanup attestation; only the shutdown result can supply the runner's existing in-process evidence.

Fault-injected OS probes/signals around real local Node children cover delayed disappearance, persistent/permission-denied probes, signal errors and cached failure; the existing real descendant/escalation fixtures still pass. These fault-injection tests do not create real EPERM, unkillable groups or escaped descendants. Immediate reap may still remain unresolved, and a process group does not cover descendants that escape it. No remote-host cleanup evidence, cgroup containment, automatic release/unquarantine or live Telegram/FFmpeg acceptance is added here.


### Shutdown admission and operator container boundary

Public `VoiceProcess.request()` is fenced synchronously when shutdown begins; callers cannot inject health/control/leave frames while the single internal leave proceeds through a private send path. Existing pending work is rejected/closed conservatively, unbound shutdown remains unclean, and concurrent callers retain the same cleanup promise. Two admission regressions observed RED before the change; four tests cover immediate/microtask public calls, pending work and unbound shutdown. This does not add native cleanup attestation or enable onboarding.

The multi-stage Dockerfile builds TypeScript with Node 22 then prunes development dependencies, and runs compiled JavaScript on a Python 3.11 Debian Bookworm runtime with isolated locked Kurigram/native dependencies, FFmpeg and tini. Non-root UID 10001, explicit source copies and secret/session/media context exclusions are included. No server/port, polling handlers or cloud resources are created. Base tags and OS package versions are not immutable locks: record resolved digests and FFmpeg versions with test evidence and review updates. Docker build/runtime validation is blocked here by the absent engine; static contract tests are not an image/native compatibility test. The bounded runner exits on an empty queue, so automatic restart plus enqueue arguments is unsafe deployment admission, not an always-on bot lifecycle. See README for controlled Docker/Render testing and remaining gates.


### Owner-selectable playback destination — initial durable slice

Required destinations are `vc` and `webapp` per bot/clone, default VC, not an implicit mixed-output mode. `PlaybackPreferences` reads/writes `bots.playbackPreference` and `playbackPreferenceRevision`; the same atomic update predicates botId, current ownerId, non-suspension and expected revision. Legacy absence is revision zero only if both fields are absent. Malformed/partial stored state fails closed. Writes request majority acknowledgement, never upsert, project only preference data on read, and return unapplied desired state. A network error is not automatically retried. Internal callers must derive ownerId from a trusted authenticated principal; the operator CLI's environment is not authentication.

The existing operator VC entrypoint reads a startup snapshot inside its authenticated supervisor, before queue initialization/enqueue or assistant access. A WebApp choice throws the classified `WEBAPP_PLAYBACK_NOT_AVAILABLE`; no VC fallback, media URL or browser room is created. Mode writes during active VC do not revoke ownership or hot-switch outputs; next startup admission is the application boundary. Existing cleanup/quarantine still gates any restart, regardless of the desired mode. This does not implement mode-specific desired/applied acknowledgement, historical revisions/outbox delivery or full settings management.

Future WebApp playback must use independently implemented Telegram initData verification, fresh tenant/actor authorization, short-lived secret-safe room sessions, distinct listen/control rights, authorized media delivery and actual browser playback state. No browser volume/pause may masquerade as VC control, and no browser timer is native-end evidence. Independent 2D-first UI with optional later 3D remains the design; upstream Playeon licensing is unchanged. Live Phase 0 and ownership/recovery gates still precede deployment of those capabilities.


### Render private-test deployment boundary

Root `render.yaml` now targets **separate bot-room-server and Next WebApp Docker services** under `deploy/render`, not the root operator VC Dockerfile. Original Playeon attribution/provenance remains; no new upstream source changes. The bot keeps tsx/source discovery and builds better-sqlite3 via npm lifecycle scripts (compiler/Python available). FFmpeg and pinned yt-dlp are included. Its mounted session directory is initialized by a narrowly scoped root bootstrap, then gosu/exec drops to node before upstream imports. Tini forwards signals; no claim of verified full native/room drain. The web service runs as node, builds using only public origin/username arguments, and receives secrets solely at runtime. Disk/session credentials must not be committed or shared.

A pure startup validator denies missing production auth/secret/database bindings, development bypass, token-ID mismatch, invalid ports/administrator lists, upstream/local host defaults, credential-bearing URL origins and URL paths/queries. Render's PORT maps to the room server and Next binds 0.0.0.0. Public origins must be supplied/verified; shared secret/token/Mongo settings reference the bot service. Changing browser-public origins/names requires a WebApp rebuild. Blueprint YAML has been parsed locally; the actual Render schema/API and Docker images have not been executed here.

The template proposes two paid starter services plus a session disk; no resources are created by editing files. Dedicated external Mongo/Redis and BotFather's named `room` Mini App are operator prerequisites. Exactly one bot instance/token consumer; auto-deploy off and rooms remain process-local. This is a personal-evaluation browser-path deployment, not full platform tenant isolation, native VC, safe seamless restart or owner-mode integration. Existing upstream URL room/media-token transport, authorization/logging/rate-limit/recovery review and failed lint remain blockers to public production exposure. Full platform gates and commercial licensing restrictions are not waived by this template.


### Single-container full Playeon test application

The user's deployment clarification supersedes the default two-service template: root `Dockerfile.bot` now builds **both** vendored applications and runs bot, Next and Nginx under one supervisor/tini on one Render service. Root `render.yaml` points to it; the previous split template is preserved as `deploy/render/split-services.yaml` with its original Dockerfiles. Root Python VC image and vendored source/provenance remain unchanged. Mongo and Redis are external services, not disposable embedded data stores.

One explicit `PUBLIC_APP_URL` and `BOT_USERNAME` feed browser-public build arguments; runtime derives matching bot/web origins and bot ID. Secrets never become build arguments. Gateway routes ordinary `/room` to Next but WebSocket `/room` to the bot; preview/logo/avatar/media/video routes go to the bot, other paths to Next. Streaming buffering/access logging are disabled. `/health` reaches a local aggregate which requires both application's HTTP endpoints to succeed within a bounded fetch timeout, not merely an open gateway socket. Reserved internal ports are rejected. Bot/session disk ownership is initialized before gosu drops application privileges. The supervisor terminates all immediate child services on shutdown or any child exit, then escalates after 10 seconds; this is not native descendant/remote-host cleanup attestation.

Tests cover configuration derivation/denials, actual loopback HTTP aggregate health, gateway and image contracts. Docker/Nginx syntax/execution and WebSocket/range proxy end-to-end behavior have NOT been executed here because the engine/nginx binary are unavailable. Live auth, database, playback, resource and termination acceptance remain open. This is the full upstream bot/browser app packaged together, **not** the planned fully integrated multi-tenant/native-VC platform. Original attribution, licensing, inherited room-token transport and known lint/security/recovery limitations remain recorded.


### Default-image correction after observed Render startup failure

User supplied `https://multi-musicbot.onrender.com` and a successful root Python-image build followed by `PHASE0_EXECUTION_FAILED`. This proves image selection/startup failure, not a specific missing grant/credential or a working live endpoint. To prevent repeated wrong-default deployment, root `Dockerfile` now starts the combined bot/WebApp/gateway. The former root image is preserved unchanged as `Dockerfile.vc`; `Dockerfile.bot` is an identical compatibility path enforced by regression test. The single-service Blueprint selects root `Dockerfile`; supplied app URL is its explicit public origin default and is a non-secret Docker build/runtime default. Bot username remains a required public build binding; secrets remain runtime-only. A sanitized startup marker identifies the combined application. No deployed Render settings, secrets or service state were changed by local edits.

All native-VC image contracts, non-root execution and existing-directory/file-collision regressions now target the explicit `Dockerfile.vc`; no tests or safety predicates were removed. The provided URL must be verified by the operator; no external HTTP probe is claimed. Combined image/Nginx/native-session/real-database/Telegram/Render acceptance, production security/lint issues and full platform integration remain open.


### Sole deployment image and corrected Docker source filtering

All four alternate Dockerfiles and obsolete split-service YAML/bootstrap/start script are removed. Only root combined `Dockerfile` remains; native-VC/application source and behavior tests are retained. Container contracts now exercise the active full-app image; directory-idempotency/content-preservation/file-collision checks run against the active session-disk bootstrap, rather than an obsolete image.

The reported real bot build failure exposed `**/logs` excluding eight `src/services/logs/*.ts` modules. `.dockerignore` now targets root/component runtime-log directories and `**/*.log`, without a broad folder-name exclusion or negation that re-includes secrets. A dev-only Apache-2.0 `@balena/dockerignore` matcher (1.0.2, no runtime dependencies) tests actual Docker-style filtering for every pinned bot/web source path and representative secret/runtime/build outputs. It is not a new app/runtime dependency. Reconstructed filtered source reproduced all eight TS2307 errors before the fix and real TypeScript succeeds after; Docker/Nginx execution and native/live acceptance remain unverified.


### Shutdown-fenced HTTP readiness

The deployment health handler is shared from the already-copied `full-config.mjs` and used by the real combined supervisor. It checks the stopping fence before admitting downstream probes and again after their completion. A late healthy response cannot restore readiness once shutdown starts; a failed/rejected probe yields HTTP 503 with fixed `not ready` text, never raw downstream errors. Healthy responses remain HTTP 200 with no-store, and unknown paths remain 404. No readiness result is cached. This is process-admission health only, not playback, assistant cleanup or native release evidence.

Four actual loopback HTTP tests use controlled downstream promises, covering timely healthy/unknown path, in-flight probe crossing shutdown, no new probes once stopping, and failed/rejected probes. The two behavioral regressions were observed RED before fixing the fence/error handling. No additional Dockerfile or dependency is introduced. Original process-supervision signal/escalation policy and broader native/Render acceptance limitations remain unchanged.


### Single-flight downstream health probes

The existing shared health handler now retains one unsettled probe per process. Overlapping requests await that same evidence rather than multiplying bot/Next HTTP fetches; success and failure both clear the slot, and a subsequent request probes afresh. Synchronous throws/rejections become unready, with no detached rejected promise. The stopping fence is checked on request admission, immediately before deferred probe dispatch, and after settlement, so sharing cannot restore readiness or start new downstream work across shutdown. This limits downstream probe concurrency, not incoming request rate or general DoS resistance.

Three observed RED regressions precede the changes: duplicate downstream admission on success/rejection and shutdown between scheduling and dispatch. Seven total handler tests pass, including actual loopback HTTP and controlled concurrent-response doubles. No new dependency, Dockerfile, environment input or vendor modification. Existing two-second production fetch abort behavior remains; this does not make arbitrary non-settling injected work bounded or attest to native cleanup.


### Dashboard presentation slice

Replace the vendored placeholder home page with independently written, CSS-module-isolated responsive dashboard presentation: navigation, 2D/3D room descriptions, public bot/room entry, explicit clone-management unavailable state, safe setup guide and original attribution. Public username is allowlist-validated before constructing a Telegram link; no private repository data or secrets are queried/rendered. The visual record/waveform is decorative, aria-hidden and deterministic, not playback progress. Disabled clone control is described accessibly; keyboard focus, skip link, mobile layout and reduced-motion treatment are included. No new dependency or Dockerfile.

This is public presentation, not an authenticated owner workspace, bot provisioning, live fleet statistics or settings application. Clone actions remain disabled until authorization/lifecycle backend gates are met. Existing room entry still requires signed Telegram context. Upstream baseline provenance records the deliberate page change; the new independent stylesheet is additive. Production Next build and changed-page ESLint pass; static contract tests and local HTTP response checks do not replace screenshot/browser interaction/accessibility verification or real Telegram acceptance.


### Searchable command toolkit

Independent dashboard command-guide client component uses a typed, bounded, literal case-insensitive local filter over 11 documented bot commands. Tests verify every name against its actual vendor command file, uniqueness, description/permission notes, empty/no-result and literal search behavior. Guide never dispatches a Telegram message, reads secrets, fetches tenant data or changes playback; actual authorization/group prefixes remain server/bot responsibilities. Native HTML disclosure help and labeled search, live result count, clear/no-result actions and responsive CSS are added. Page provenance hash updated; upstream attribution preserved. Clone authentication/lifecycle and native-VC integration remain unavailable. Production build and changed-file lint pass; no screenshot/browser interaction acceptance is claimed.


### Gateway privacy headers and sensitive-response cache policy

The sole full-app gateway sets no-referrer/nosniff on success and error responses, hides upstream X-Powered-By/Referrer-Policy, and explicitly disables proxy caching/storage. Exact HTTP/WebSocket room and bot preview/logo/video/media/avatar routes hide upstream cache policy and emit private,no-store. Bot asset routes also hide Expires. Both sensitive locations repeat security headers because an Nginx child location with add_header does not inherit the parent header list. Range/Accept-Ranges/Content-Range forwarding, buffering-off and upgrade routing remain unchanged; Next static assets retain upstream caching.

Two missing-protection cases observed RED before changes. Four gateway tests check policy, inheritance, embedding/upgrade compatibility and range-header configuration; existing route assertion was adapted to multiline syntax without relaxing its target. No frame-denial/CSP policy was introduced that would block Telegram embedding or 3D/media sources. These are static configuration checks, not an executed Nginx/browser test. Inherited URL bearer tokens, backend logs, authorization/session revocation and broader production/Render acceptance remain unresolved.
