# Building handy-voice

handy-voice is Handy (https://github.com/cjpais/Handy) with a set of patches. The patches carry the whole
voice layer: Handy's changes and a top-level `voice\` folder with the rules engine (`voice\rules-engine`), its
scripts (`voice\scripts`) and the rules-file doc (`voice\docs\RULES-FILE.md`). This repository holds the
patches in `patches/`, one per commit on top of upstream commit `da0efb5e`, and the scripts in `scripts/` that
apply and refresh them. The patched Handy clone itself, `handy-upstream/`, is not committed (it is in
`.gitignore`); `scripts/apply-patches.ps1` recreates it.

These steps are for Windows 11 x64 in PowerShell.

## 1. Prerequisites

Install once, then open a NEW terminal so the PATH and `VULKAN_SDK` changes apply:

    winget install --id Kitware.CMake -e
    winget install --id KhronosGroup.VulkanSDK -e
    winget install --id Oven-sh.Bun -e
    winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

You also need git and Rust (https://rustup.rs, stable). Check everything:

    git --version; cmake --version; bun --version; rustc --version; echo $env:VULKAN_SDK
    & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath

git must have `user.name` and `user.email` set, because `git am` records you as the committer.
More detail: `docs/SETUP-WINDOWS.md`, and `BUILD.md` in the Handy repository (including its Windows
path-limit troubleshooting).

## 2. Recreate the patched Handy

From the root of this repository:

    powershell -ExecutionPolicy Bypass -File scripts\apply-patches.ps1

This clones https://github.com/cjpais/Handy.git into `handy-upstream\`, checks out `da0efb5e`, creates branch
`voice-layer`, and applies `patches\*.patch` in order with `git am --3way`. Each commit keeps its original
author. The script refuses to run if `handy-upstream\` already exists and is not empty, and it never builds.
If a patch fails, it stops and tells you how many patches went in and how to abort.

Another folder works too (`-Target D:\somewhere\handy-upstream`). The rules engine is inside the clone, in
`voice\rules-engine`, so the clone builds on its own.

## 3. Build and run

Handy's `AGENTS.md` lists one file the dev build needs, the Silero VAD model:

    cd handy-upstream
    New-Item -ItemType Directory -Force src-tauri\resources\models | Out-Null
    curl.exe -L -o src-tauri\resources\models\silero-vad-v6.2-F32.gguf https://huggingface.co/handy-computer/silero-vad-v6.2-gguf/resolve/main/silero-vad-v6.2-F32.gguf

Then:

    $env:CARGO_BUILD_JOBS = 4    # caps peak RAM on a 16 GB machine
    bun install
    bun tauri dev

The first build compiles the native speech libraries and takes a long time; later ones are incremental. Close
heavy browser tabs before the first one. `bun run tauri build` makes an installer instead of a dev run.

Quit any installed Handy (tray icon, right-click, Quit) before starting the dev build: both use the same app
data folder and the same hotkey.

## 4. Turn on voice rules, session mode and Jarvis commands

All three are off by default, so the patched build behaves like stock Handy until you turn them on. Quit Handy
first (the script refuses while it runs, because Handy rewrites its settings file), then, from
`handy-upstream\`:

    powershell -ExecutionPolicy Bypass -File voice\scripts\voice-rules.ps1 -On            # formatting + spoken "send"
    powershell -ExecutionPolicy Bypass -File voice\scripts\voice-rules.ps1 -Session -On   # hands-free session mode
    powershell -ExecutionPolicy Bypass -File voice\scripts\voice-rules.ps1 -Jarvis -On    # "Jarvis" voice commands

`-Off` turns any of them off again. The script edits `%APPDATA%\com.pais.handy\settings_store.json`, after
making a timestamped backup next to it. Session mode only starts with the shortcut's Activation set to Toggle;
the script warns if it is not.

Jarvis commands ("Jarvis, scroll down", "Jarvis, new tab", "Jarvis, press enter") send **real keystrokes and
mouse-wheel events**. Try them first only in a new Notepad window and a blank browser tab, as
`docs/JARVIS-TEST-PLAN.md` describes; to abort, say "stop listening" or press the toggle hotkey. The command
list and the beeps are in `handy-upstream\voice\README.md`. Status: Jarvis v1 is implemented and manually
tested by the author on one Windows 11 laptop in single-recording and session mode; other Windows setups and
macOS/Linux are untested.

Test plans: `docs/TEST-PLAN.md`, `docs/SESSION-TEST-PLAN.md` and `docs/JARVIS-TEST-PLAN.md`.

## 5. The voice-rules file

Optional. Without it the built-in defaults apply. It lives in Handy's app data folder, next to
`settings_store.json`:

- Normal install and dev build: `%APPDATA%\com.pais.handy\voice-rules.json`
- Portable install: the portable `Data` folder.

Edits apply to the next utterance, with no restart. Format, defaults and tuning:
`handy-upstream\voice\docs\RULES-FILE.md`. For tuning, `python voice\scripts\history_peek.py --last 300` (from
`handy-upstream\`) lists recent dictation worth checking; it reads only a temporary copy of Handy's history.

## How to refresh patches

After new commits on `voice-layer` in `handy-upstream\`, export the patches again from the root of this
repository:

    powershell -ExecutionPolicy Bypass -File scripts\export-patches.ps1

It runs `git format-patch da0efb5e..voice-layer` into a temporary folder and checks every patch: one patch per
commit, no "claude", "anthropic" or "co-authored" in any patch, and every `From:` line is
`Gautham Balaji <94360380+gautham-balaji@users.noreply.github.com>`. Only if all checks pass does it delete the
old `patches\*.patch` and copy the new ones in. Uncommitted changes in `handy-upstream\` are never exported.
Review `git diff patches` and commit the result. Re-run `scripts\apply-patches.ps1` into a temporary
`-Target` to confirm the new set still applies.

If `voice-layer` is ever rebased onto a newer upstream commit, change the base commit in both scripts
(`-Base`).
