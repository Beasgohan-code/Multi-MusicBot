# Assistant controls — read-only first increment

## Scope and architecture

User delegated scope selection after asking for assistant controls. This increment
chooses bounded diagnostics, not account mutation. `assistant_controls` is routed
before the broader sudo handler, requires a configured owner and rejects anonymous
sender-chat commands. Sudo alone is not sufficient. Fleet details are restricted
to private chats; group checks accept only the current group's identity.

- `/assistants [page]`: eight configured slots per page, health flag, client presence,
  call counter and sticky assignment counts. Zero slots gets configuration guidance.
- `/assistant INDEX`: one slot's local flags, compiled MTProto support, load counters
  and actionable guidance. No account user IDs, sessions, dialogs or group IDs.
- `/assistantcheck [INDEX]`: current group's active-call record takes precedence
  over its existing sticky assignment. An explicit index selects an observation
  target only. Unknown slots reject; missing assignments are never allocated.
- `/assistanthelp`, or `help` on any command: usage and limitations.

Manager additions are read-only assignment/index lookups. They translate internal
zero-based slots to public one-based assistant indices without invoking the existing
assignment/failover routine. Existing playback allocation is untouched.

Fresh Bot API membership checks run only for a locally healthy assistant with a
present MTProto client. At most two checks run concurrently per process. Two member
requests run in parallel, each with a four-second timeout; denial/error/unknown
identity returns unknown, never assumed rights. Replies have a three-second bound.
No raw network errors, session data or invite links are placed in replies/logs.
Fleet listing is bounded in output, though per-slot assignment-count scans scale
with the number of local assignment records.

## Acceptance and verification

Implemented owner/scope checks, positive-index/page parsing, empty/unknown states,
no-assignment/no-failover reads, bounded membership calls and explicit uncertainty.
Source tests check dispatch/authorization/side-effect exclusion. Native tests cover
page overflow/invalid input, health guidance and assignment reads including an
unhealthy sticky assignment without failover. Native tests have not run here:
there is no Rust toolchain. Rust syntax parsing is not typechecking. Live Telegram,
MTProto, Mongo and audible playback are not verified by these source checks.

Required integration gates: owner versus sudo/non-owner; anonymous sender rejection;
private versus group requests; disconnected/revoked account; API refusal/timeouts;
restricted/left/banned membership; concurrent check saturation; concurrent playback
allocation during inspection; zero-config and non-MTProto builds. Confirm diagnostic
reads leave assignment maps, health flags, membership and active calls unchanged.

## Deliberately not included

No arbitrary cross-chat inspection, reconnect, forced healthy flag, reassignment,
join, leave-all, logout/session rotation, credential entry/export, or mass messaging.
Those operations need explicit lifecycle/ownership rules and integration tests before
being exposed. Read-only controls need no new durable settings: they inspect the
existing runtime. Flags/counters are process-local non-atomic observations, not a
transactional snapshot, proof of current authorization, open VC, ability to speak,
or sound. Bot API visibility can be incomplete. A call record may be stale and its
assistant may differ from a sticky assignment. No automatic recovery is performed.

## Reference comparison boundary

Existing Aoi-derived assistant allocation, connection and invite-join facilities
were inspected, not copied anew. The earlier pinned ShizuMusic review remains a
music-feature reference, not evidence of matching every assistant command in that
repository. This increment adds an independently implemented operational UI over
existing facilities; it does not claim full parity with unreviewed repositories.
