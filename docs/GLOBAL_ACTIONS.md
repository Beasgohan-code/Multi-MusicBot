# Global Actions: architecture and acceptance

## Architecture

`plugins/global_actions.rs` owns owner authorization, policy writes, targeting,
lists, scoped bulk confirmation and the Telegram fanout ledger. The sudo router
delegates before its broader sudo authorization; sudo alone does not authorize
global actions. The new/edited-message paths call enforcement before other
moderation/command handlers. The help grid adds a Global Actions category.

Ban documents use `gban` storage; mute uses management settings at chat scope 0
with `gmute:USER` keys. Mongo acknowledgement precedes local cache application.
Legacy ban documents default active; missing revisions default to zero. Duplicate
legacy documents reject individual policy operations. New documents use
deterministic IDs; policy CAS requires revision and absence of an operation token.
A durable pending group precedes each Telegram mutation. Only successful Telegram
acknowledgements enter/remove applied groups. Lost/failed requests preserve the
pending fence; lost Mongo acknowledgements also stop the operation. Legacy
unfenced database write helpers were removed to avoid a second mutation path.

## Acceptance status

Implemented: owner-only single actions and list aliases, protected identities,
reply/ID/fresh username validation, pagination, policy hydration, bounded fanout,
recorded-only unban, new/edited-message deletion, scoped expiring single-use bulk
confirmation, snapshot revision checks, per-attempt counts, and status inspection.

Local Python checks assert source contracts only. Native unit tests cover policy
compatibility, typed ledger extraction and key separation, but cannot run here:
no Rust toolchain is installed. No Telegram/Mongo integration or crash/recovery
experiment has run. These are implementation claims, not production validation.

## Required deployment verification / remaining gates

- Compile and run Rust tests; exercise actual Telegram and Mongo APIs in isolation.
- Verify denied sudo/non-owner, bot/owner/admin protection and username reassignment.
- Verify concurrent claims, duplicate legacy records, cross-chat confirmation,
  expired/replayed tokens and changed snapshot revisions with real Mongo.
- Inject process death and lost acknowledgements before/after each ledger/API step;
  confirm no blind repeat, and reconcile stranded operations using authoritative
  Telegram state and database backups before any manual fence change.
- Confirm deletion rights, denied ban rights, pre-existing bans, recorded-only
  unban, partial fanout and startup hydration. Never test on production groups.

## Deliberate limitations

Use a separate database per bot and a single active process; caches do not refresh
across replicas. No join-event enforcement or historical-message sweep. Message
volume exceeding the eight deletion slots is skipped, not queued indefinitely.
No automatic fence recovery; `/globalstatus` does not authorize or perform
recovery. A pre-existing ban check and subsequent ban are not atomic with manual
Telegram moderation. Later manual re-bans are indistinguishable. Mongo driver
waits and in-flight API work can exceed scheduling budgets. Confirmation snapshots
are memory-only and invalidated by restart. English help is not fully localized.

## Usability increment

Single-action reasons are optional, limited to 240 characters on one line, HTML
escaped on display, and written inside the existing policy claim CAS (no second
unfenced write). A reply determines identity; all argument text is its reason.
Otherwise the first token determines identity and the remainder is the reason.
The last explicitly supplied reason is retained across automatic enforcement and
reason-free changes; it is not a full reason history. Never include credentials.

Mute receipts no longer display irrelevant group-ban counters. Ban attempts retain
up to five group notes, including specific permission/member/pre-existing-state
skips. An unconfirmed group displaces an ordinary skip if necessary so its failure
is visible. Read-only status bypasses the mutation mutex and returns current Mongo
state, not a transactional multi-policy snapshot. It includes ten recorded IDs at
most, not an exhaustive export. Safety/fanout/recovery limitations above still apply.
