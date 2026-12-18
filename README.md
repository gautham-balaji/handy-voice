# handy-voice

An offline, hands-free voice layer for Windows, built on Handy (https://github.com/cjpais/Handy), the offline
speech-to-text app by CJ Pais, used under the MIT License. It adds spoken formatting ("new line",
"bullet point", spoken punctuation), a spoken "send" that pastes and then presses Enter, and a hands-free
session mode that cuts each utterance at a pause, with no hotkey press per sentence. Everything runs
locally and deterministically, with no LLM in the path. English only.

"handy-voice" is a placeholder name. Handy is open source, but its name, logo, icon and brand assets are not,
so this project will get its own name and branding before it is published.

## What is here

- `rules-engine/`: the rules engine (Rust crate `voice-rules`). It is independent of Handy and has its own tests.
- `patches/`: the changes to Handy, one patch per commit on top of upstream commit `da0efb5e`.
- `scripts/`: `apply-patches.ps1` recreates the patched Handy; `export-patches.ps1` refreshes `patches/`;
  `voice-rules.ps1` turns voice rules and session mode on or off; `history_peek.py` reviews recent dictation.
- `docs/`: `BUILDING.md` (start here), `RULES-FILE.md`, test plans and design notes.

## Status

Early, personal use. Voice rules (formatting and spoken "send") pass their test plan in the dev build. Session
mode is implemented behind a setting that is off by default; its voice test plan is `docs/SESSION-TEST-PLAN.md`.
Voice commands are not started yet. No releases: build from source with `docs/BUILDING.md`.

## License

MIT, see `LICENSE`. `NOTICE` carries Handy's copyright and license notice, which also covers the Handy
source changed by the files in `patches/`.
