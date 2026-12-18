# handy-voice

An offline, hands-free voice layer for Windows, built on Handy (https://github.com/cjpais/Handy), the offline
speech-to-text app by CJ Pais, used under the MIT License. It adds spoken formatting ("new line",
"bullet point", spoken punctuation), a spoken "send" that pastes and then presses Enter, a hands-free
session mode that cuts each utterance at a pause, with no hotkey press per sentence, and "Jarvis" voice
commands ("Jarvis, scroll down", "Jarvis, new tab", "Jarvis, press enter") that run a small, fixed set of
actions instead of pasting text. Everything runs locally and deterministically, with no LLM in the path.
English only.

"handy-voice" is a placeholder name. Handy is open source, but its name, logo, icon and brand assets are not,
so this project will get its own name and branding before it is published.

## What is here

- `patches/`: the changes to Handy, one patch per commit on top of upstream commit `da0efb5e`. They include
  the voice layer itself, a `voice/` folder in the patched Handy: the rules engine (Rust crate `voice-rules`,
  independent of Handy, with its own tests), `voice-rules.ps1` to turn voice rules, session mode and Jarvis
  commands (`-Jarvis`) on or off,
  `history_peek.py` to review recent dictation, and `RULES-FILE.md`, the voice-rules file reference.
- `scripts/`: `apply-patches.ps1` recreates the patched Handy in `handy-upstream/`; `export-patches.ps1`
  refreshes `patches/`.
- `docs/`: `BUILDING.md` (start here), test plans and design notes.

## Status

Early, personal use. Voice rules (formatting and spoken "send") pass their test plan in the dev build. Session
mode is implemented behind a setting that is off by default; its voice test plan is `docs/SESSION-TEST-PLAN.md`.
Jarvis voice commands (v1) are implemented behind a setting that is off by default; manually tested by the
author on one Windows 11 laptop in single-recording and session mode with `docs/JARVIS-TEST-PLAN.md`; other
Windows setups and macOS/Linux untested. Jarvis sends real keystrokes: read the safety notes in that test plan
before turning it on. No releases: build from source with `docs/BUILDING.md`.

## License

MIT, see `LICENSE`. `NOTICE` carries Handy's copyright and license notice, which also covers the Handy
source changed by the files in `patches/`.
