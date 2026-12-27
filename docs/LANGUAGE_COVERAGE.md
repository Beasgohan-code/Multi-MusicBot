# Language coverage and acceptance

50 selectable message catalogues. Added Bulgarian (`bg`), Slovak (`sk`) and Filipino (`fil`).
The three new catalogues are starters, not full translations. Existing locale names
and reviewed/imported text remain in place; no English padding was inserted.

## This increment

- Added independently drafted player headings, title/duration/requester labels, audio/video/live/Telegram source labels, duration fallbacks and pause/resume/skip/stop controls to 40 previously incomplete locales and the three new starters.
- Preserved the seven original catalogues (English and six already-localized player packs). New starter screens include navigation, language-save failures and honest resource/ping labels.
- Runtime message lookup rejects blank or mismatched numbered placeholders and falls back to English; reordering placeholders is allowed. This protects every locale, but does not validate semantic translation accuracy or localize hard-coded feature text.
- `scripts/audit_locales.py` audits every YAML catalogue for duplicate keys, non-string/blank messages and numbered placeholder identity. Requires PyYAML like existing import tooling. No new Rust dependency.
- New translations are draft text requiring native-speaker review, especially right-to-left display, terminology, scripts and long mobile button labels. Telegram renders text; local artwork/Quotly font shaping is unchanged.

## Audit snapshot

English reference: 1095 keys. All 50 catalogues parse; zero duplicate, blank, non-string or numbered-placeholder errors.
Presence is NOT translation completeness: shared words/commands can legitimately equal English.
Fallback counts concern message catalogues only, not help files, command aliases or hard-coded strings.

| Locale | Messages | English keys present | English fallback keys |
|---|---:|---:|---:|
| ar | 1095 | 1095 | 0 |
| as | 1095 | 1095 | 0 |
| bg | 38 | 38 | 1057 |
| bn | 385 | 385 | 710 |
| ckb | 1095 | 1095 | 0 |
| cs | 38 | 38 | 1057 |
| da | 38 | 38 | 1057 |
| de | 376 | 376 | 719 |
| el | 38 | 38 | 1057 |
| en | 1095 | 1095 | 0 |
| es | 382 | 382 | 713 |
| fa | 38 | 38 | 1057 |
| fi | 38 | 38 | 1057 |
| fil | 38 | 38 | 1057 |
| fr | 379 | 379 | 716 |
| gu | 38 | 38 | 1057 |
| he | 38 | 38 | 1057 |
| hi | 1095 | 1095 | 0 |
| hu | 38 | 38 | 1057 |
| id | 375 | 375 | 720 |
| it | 377 | 377 | 718 |
| ja | 38 | 38 | 1057 |
| kn | 38 | 38 | 1057 |
| ko | 38 | 38 | 1057 |
| ml | 385 | 385 | 710 |
| mr | 38 | 38 | 1057 |
| ms | 381 | 381 | 714 |
| my | 1095 | 1095 | 0 |
| ne | 38 | 38 | 1057 |
| nl | 38 | 38 | 1057 |
| no | 38 | 38 | 1057 |
| or | 38 | 38 | 1057 |
| pa | 385 | 385 | 710 |
| pl | 383 | 383 | 712 |
| ps | 38 | 38 | 1057 |
| pt | 381 | 381 | 714 |
| ro | 38 | 38 | 1057 |
| ru | 383 | 383 | 712 |
| si | 38 | 38 | 1057 |
| sk | 38 | 38 | 1057 |
| sv | 38 | 38 | 1057 |
| sw | 381 | 381 | 714 |
| ta | 387 | 387 | 708 |
| te | 386 | 386 | 709 |
| th | 38 | 38 | 1057 |
| tr | 1095 | 1095 | 0 |
| uk | 385 | 385 | 710 |
| ur | 38 | 38 | 1057 |
| vi | 380 | 380 | 715 |
| zh | 38 | 38 | 1057 |

## Verification and remaining gates

Python checks cover persisted translation keys and audit behavior, including duplicate keys, blanks, invalid placeholders and allowed reordering. Native Rust tests for runtime fallback are added but unexecuted without a toolchain. Syntax parsing is not typechecking. No live Telegram rendering or native-speaker review has been performed.

English fallbacks intentionally remain for untranslated management/help/player-menu features. Assistant Controls, Global Actions and Quotly still contain hard-coded English UI; this increment does not claim full coverage. Existing pinned Fiona attribution is retained in `TRANSLATIONS.json` and license files. New player additions and starter drafts are independent, not newly imported Fiona translations.

Run: `python3 scripts/audit_locales.py` after installing PyYAML in a tooling environment. No catalogue text is sent to translation services. No CI checks or pushes were performed.

## Menu and channel-label follow-up

The 43 expanded/starter packs now include replay, playlist, menu, suggestions,
autoplay-on/off and Support/Updates button labels, in addition to the first player
increment. The original seven packs retain their existing controls, with the updates
button label clarified. URLs come from configuration, not translations: support
uses `SUPPORT_GROUP` (default @ChisaSupport); updates uses `SUPPORT_CHANNEL`
(default @ChisaUpdates). Explicit deployment values override both defaults.
Coverage table refreshed after this increment. Draft text still needs native review;
this is not full-feature translation completion.
