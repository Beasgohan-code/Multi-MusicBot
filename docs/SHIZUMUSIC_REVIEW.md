# ShizuMusic reference review

Reviewed `Badmunda05/ShizuMusic` at commit
[`a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4`](https://github.com/Badmunda05/ShizuMusic/tree/a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4).
This is a source-level review, not a deployment, security audit or benchmark.

## License and compatibility

The pinned [LICENSE](https://github.com/Badmunda05/ShizuMusic/blob/a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4/LICENSE)
is MIT, copyright 2026 Bad Munda. Its Python/Pyrogram/Py-TgCalls/Nextgram
implementation is not a drop-in Rust/Teloxide component. No source code,
transport, API client, credentials or assets were imported. These are design
references; any future substantial code reuse must retain the MIT notice and
attribution and receive a separate compatibility/security review.

## Ideas applied in this increment

- **Readable information hierarchy.** Its [play commands](https://github.com/Badmunda05/ShizuMusic/blob/a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4/ShizuMusic/modules/play.py)
  group rich headings and key/value details rather than giving each field its
  own separated emoji row. Chisa's independently implemented queue log now has
  Chat info / Requested by / Track details sections following the user's example.
- **Correct channel identity.** The [player's `_chat_name`](https://github.com/Badmunda05/ShizuMusic/blob/a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4/ShizuMusic/core/player.py)
  checks that the origin message belongs to the target chat. Chisa now accepts
  chat context only when IDs match; unavailable destination metadata is marked
  unavailable, not replaced with the origin group's identity. No network lookup
  was added to the command path.
- **Small, bounded metadata.** Resolved title, known metadata-source label and
  requester identity are enough for a useful card; raw queries/media URLs and
  arbitrary platform text are not added to the event payload.

## Existing overlap retained, not advertised as new

- Owner-only logger toggle and destination gating: compare
  [logtoggle.py](https://github.com/Badmunda05/ShizuMusic/blob/a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4/ShizuMusic/modules/logtoggle.py)
  and [utils/logs.py](https://github.com/Badmunda05/ShizuMusic/blob/a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4/ShizuMusic/utils/logs.py).
- Premium emoji fallback: the reference player's `_send_panel` includes a plain
  emoji fallback; Chisa already has its own shared rich-client fallback.
- Playlists, radio/channel playback and playback controls already exist in Chisa.

## Useful candidates, deliberately not imported here

The [autoplay implementation](https://github.com/Badmunda05/ShizuMusic/blob/a439f2cd429284d82e9bf4f21a7dddfb3dbdf0b4/ShizuMusic/core/autoplay.py)
uses a bounded recent-history deque, queue-aware candidate deduplication,
per-chat locks and background candidate prefetch. Candidate work for Chisa:

1. Compare its existing exclusions/advance locks with recent-history behavior;
   add missing repeat avoidance with deterministic tests, not a wholesale rewrite.
2. Evaluate bounded next-track prefetch with cancellation on stop/force-play,
   ownership fencing and resource caps. Do not claim faster playback without
   measured integration results or download unauthorized media.
3. Consider the reference's playlist summary (count, first and next track) for
   future batch-play UI. It is not part of this logging-only increment.

No external Shizu API endpoint was configured or contacted; README instructions
for API registration were treated as reference documentation, not execution steps.
