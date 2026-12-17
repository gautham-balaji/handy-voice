# Design: hands-free session mode

Status: design spike, no code yet. Based on handy-upstream `voice-layer` (Handy v0.10.3 main).
Citations are `file:line` under `handy-upstream/src-tauri/src/`, plus the `handy-recorder` 0.1.2 crate (MIT) in the cargo registry.

Goal: one toggle starts listening; Handy transcribes and pastes utterance after utterance (voice rules and
"send" included) until the user ends the session. It must cost almost nothing while nobody speaks.

## 1. Current behavior

### 1.1 Lifecycle (one recording per toggle)
- **Coordinator stages**: `Idle`, `Recording(binding)` and `Processing` (`transcription_coordinator.rs:152-158`).
  - One thread serialises key edges and cancels, and runs the `Start`/`Stop` effects (`:584-657`, `:735-757`).
  - A press during `Processing` is remembered or forgotten so toggle parity holds (`:126-149`, `:346-361`).
  - A remembered press starts only when the pipeline drains (`on_processing_finished`, `:517-531`).
- **Start** (`actions.rs:540-721`):
  - Kicks off the model load and VAD preload.
  - Picks `VadPolicy`: `Streaming` if the model streams, `Offline` otherwise, `Disabled` if VAD is off (`:604-609`).
  - Calls `tm.start_stream()` when `live_decode` says so (`:617-619`), then shows the overlay and sets the tray icon (`:584`, `:626-630`).
  - Calls `rm.try_start_recording` (`:644`). A readiness thread plays the start chime and applies the mute on the first audio chunk (`:644-698`).
- **Audio manager** (`managers/audio.rs`):
  - States `Idle | Recording | Stopping` (`:341-346`).
  - `try_start_recording` opens the mic (on-demand mode) and lends the VAD to a fresh `CaptureSink` (`:1139-1207`).
  - `stop_recording` (`:1346-1417`):
    - waits `extra_recording_buffer_ms`;
    - `collect_recording` stops the recorder, takes the samples and returns the VAD (`:1061-1099`);
    - sets `Idle` and closes the mic in on-demand mode (or schedules a lazy close);
    - pads clips shorter than 1 s.
- **Stop** (`actions.rs:723-1091`) sets tray/overlay to transcribing and plays the stop chime, then spawns the pipeline (`:765`):
  1. `stop_recording`
  2. save the WAV
  3. `transcribe_recording`, which uses the live result or a batch decode (`managers/transcription.rs:987-991`)
  4. post-process
  5. history `save_entry` (`:885`)
  6. transcription hook (`:900`)
  7. `apply_voice_rules` (`:913`)
  8. paste on a dedicated thread (`:947`)
- **Reset**: `FinishGuard` drops at pipeline end and calls `notify_processing_finished` (`actions.rs:137-150`). The coordinator then returns to `Idle` and only another press starts a new recording.

### 1.2 VAD
- **Engines**: Silero GGUF at threshold 0.3, run through transcribe-cpp on 1 CPU thread with 512-sample frames; or Earshot at threshold 0.5, pure Rust with 256-sample frames.
  - Thresholds: `managers/audio.rs:22-23`; constructors at `audio_toolkit/vad/silero.rs:20-57` and `vad/earshot.rs:18-30`.
- **Smoothing** (`vad/smoothed.rs:54-120`):
  - Pre-roll 450 ms, onset 60 ms, hangover 450 ms offline or 1650 ms streaming.
  - These are code constants (`vad/mod.rs:5-8`), applied in `managers/audio.rs:457-497`.
- **Settings**: only `vad_enabled` and `vad_backend` (`settings.rs:555-558`). Thresholds and timings are not settings.
- **No end-of-speech event.**
  - `SmoothedVad` tracks the speech-to-silence transition internally (`smoothed.rs:103-111`).
  - `CaptureSink::process_chunk` simply drops `Noise` frames (`audio_toolkit/audio/sink.rs:194-202`).
  - VAD therefore only trims silence. Recording ends on a hotkey, a cancel, or a mic failure.
- **End-of-turn models are catalog-only.**
  - `smart-turn-v3.2` (BSD-2-Clause, 8M params, Q8_0 10.7 MB) and `sava` (Apache-2.0, 26M params, Q8_0 28.5 MB) have role `turn` in `catalog/catalog.json`.
  - Handy loads only `asr` models (`catalog/mod.rs:317-320`). Nothing wires a turn model.

### 1.3 Always-on mic and streaming
- **`always_on_microphone`** (`settings.rs:443`, default false at `:595-597`) only keeps the device stream open (`managers/audio.rs:626-665`) for lower start latency.
  - Between recordings, handy-recorder consumes and discards idle audio (`handy-recorder/src/capture/delivery.rs:29-36`).
  - It is not continuous capture. It does keep Windows' "mic in use" state on permanently.
- **Live decode** (`managers/transcription/policy.rs:28-59`): `Stream` for streaming models, `Chunked` for long-form, otherwise `None`.
  - `start_stream` spawns one worker per recording (`managers/transcription.rs:822-845`).
  - `StreamRouter::feed` receives only VAD-passed frames (`:182-189`; `sink.rs:166-169`), so no ASR runs on dropped silence.
  - Long-form chunking cuts at pauses but joins the chunks and pastes once, at stop (`audio_toolkit/chunking.rs:1-9`, `:171-178`).
  - Neither path produces per-utterance output. Their pieces are reusable: VAD-gated frames, and the cut-at-pause idea.
- **Streaming, English-capable models in the catalog** (sizes from `catalog.json` file sizes; RAM use not measured):

| id | params | license | langs | Q8_0 / smallest file |
|---|---|---|---|---|
| parakeet-unified-en-0.6b (current) | 618M | other | en | 731 MB / Q4_K_M 477 MB |
| nemotron-speech-streaming-en-0.6b | 618M | other | en | 730 MB / Q4_K_M 475 MB |
| multitalker-parakeet-streaming-0.6b-v1 | 740M | other | en | 873 MB / Q4_K_M 617 MB |
| moonshine-streaming-medium | 266M | MIT | en | 296 MB |
| moonshine-streaming-small | 140M | MIT | en | 199 MB |
| moonshine-streaming-tiny | 44M | MIT | en | 50 MB |
| nemotron-3.5-asr-streaming-0.6b | 638M | other | 32 incl. en | 751 MB |
| Voxtral-Mini-4B-Realtime-2602 | 4.4B | Apache-2.0 | 13 incl. en | 4.7 GB (too big here) |

The current model streams, so today's recordings already use `VadPolicy::Streaming` (1650 ms hangover).

## 2. Proposed design (smallest viable)

**Key decision: never stop the recorder inside a session.** Stopping and restarting per utterance loses the audio
in the gap, because the recorder discards idle chunks (`delivery.rs:29-36`). It would also block on `Processing`
(`transcription_coordinator.rs:346-361`). Instead, one recording runs for the whole session, and the sink cuts it into segments.

1. **Segmenter** (new, pure, `audio_toolkit/segmenter.rs`). It is fed `(is_speech, samples)` per VAD frame from the sink.
   - It cuts when trailing `Noise` reaches `session_silence_ms` and the segment holds at least `session_min_speech_ms` of speech.
   - It hard-cuts at `session_max_utterance_s`.
   - The effective pause is the smoothing hangover plus `session_silence_ms`. In session mode the sink uses the offline hangover (450 ms).
2. **Segmenting `CaptureSink`** (`sink.rs:84-95`, `:172-203`).
   - Optional `segments: Option<mpsc::Sender<Segment>>`.
   - On a cut it sends `std::mem::take(&mut self.samples)` with a sequence number and keeps recording.
   - `SmoothedVad` is not reset between segments, so pre-roll stays intact.
   - `finish()` returns the last partial segment as today.
3. **Session start** (`actions.rs:540`): if `session_mode_enabled` and the press locked recording (toggle), it does the following.
   - Calls `try_start_recording` with a segment sender and `VadPolicy::Offline`.
   - Skips `start_stream` (v1 batch-decodes each short segment).
   - Spawns one **session worker** thread that receives segments in order.
4. **Shared pipeline**: extract `actions.rs:773-1091` (from "samples retrieved" to the paste result) into `deliver_capture(samples, ctx)`.
   - Both normal stop and the session worker call it.
   - Per segment it does not drop `FinishGuard` (no `notify_processing_finished`) and does not call `maybe_unload_immediately`. The model stays loaded for the session.
   - The worker is serial, so pastes never overlap or reorder. `PASTE_LOCK` serialises them anyway (`clipboard.rs:17-19`).
5. **Session stop** (hotkey, idle timeout, or the "stop listening" voice command) reuses `Effect::Stop`.
   - `stop_recording` returns the final partial segment, which is queued like the others.
   - The worker drains its queue, then drops `FinishGuard`, so the coordinator returns to `Idle`.
   - Start/stop chimes play only at session start and end.
6. **Coordinator**: the session stays in `Stage::Recording`.
   - Add `Command::EndSession` (from the idle timer or a voice command). It maps to `Effect::Stop` only while `Recording`.
   - A hotkey toggle press ends the session as it ends a recording today, so there is no new parity logic.
7. **Voice-rules `control`** (engine, parent repo): `Output` gains `control: Option<Control>` (`StopListening`, `PauseListening`, `ScratchThat`).
   - It is recognized only when the whole segment is the phrase. The returned text is then empty and never pasted.
   - The engine stays Handy-independent; the CLI `--json` reports it.
   - Handy maps `StopListening` to `EndSession` and `ScratchThat` to the undo below.
8. **"Scratch that"**: the paste layer has no memory of past pastes today (nothing in `clipboard.rs`/`actions.rs`).
   - Add `LastPaste { seq, chars, method, submitted, foreground_window, at }`, recorded after a successful paste (`clipboard.rs:917-943`).
   - Undo only when all of these hold: not `submitted` (Enter already sent, so impossible), same foreground window, and within 30 s.
   - Use Ctrl+Z for clipboard methods (one paste is one undo step in most editors; unverified per app).
   - Use Backspace × chars only for single-line text with `PasteMethod::Direct`.
   - Otherwise refuse with a notice.

## 3. Patch plan (ordered small commits, each testable)

1. `feat(rules)`: `Output.control` plus phrases, recognized only as a whole utterance. Engine unit tests in the parent repo.
2. `feat`: pure `Segmenter` with unit tests covering silence, minimum speech, max length and noise blips.
3. `feat`: `CaptureSink` segmenting mode with a segment channel. Tests in `audio_toolkit/audio/sink/tests.rs` using the existing fake-VAD harness (`sink/tests.rs:47-62`).
4. `refactor`: extract `deliver_capture` from `TranscribeAction::stop` with no behavior change. The full `cargo test` must stay green.
5. `feat`: backend-only `session_*` settings with serde defaults, plus a settings test like `voice_rules_are_off_by_default`.
6. `feat`: session worker plus the start/stop session path behind `session_mode_enabled` (off by default). Manual test.
7. `feat`: `Command::EndSession` plus the idle timeout. Coordinator unit tests next to `toggle_mode_*`.
8. `feat`: map `control` (`StopListening`, `PauseListening`) in Handy.
9. `feat`: `LastPaste` plus "scratch that", with a pure decision function `undo_plan(last, now, window) -> Undo` and unit tests.
10. `feat`: session indicator (tray tooltip "Listening (session)", overlay label), end-of-session chime, and refusal to start a session with no visible indicator.

## 4. New settings (backend-only, in `settings.rs` like `voice_rules_enabled` at `:578`)

| key | default | meaning |
|---|---|---|
| `session_mode_enabled` | `false` | a toggle press starts a session instead of a single recording |
| `session_silence_ms` | `700` | silence after the VAD hangover that ends an utterance (about 1.15 s pause in total) |
| `session_min_speech_ms` | `300` | shorter speech bursts are dropped (keyboard clicks, coughs) |
| `session_max_utterance_s` | `45` | hard cut, so a monologue still pastes in pieces |
| `session_idle_timeout_s` | `120` | end the session after this long with no speech; `0` = never |

The defaults are starting points to tune in manual tests; they are not measured.

## 5. Risks and failure modes
- **Audio lost between segments**: avoided by never stopping the recorder. Remaining risk is a cut inside a word at the max-length hard cut. Mitigation: cut only on a `Noise` frame after max, and hard-cut at max + 5 s.
- **Double paste**: each segment is moved out of the buffer once (`mem::take`) with a sequence number, and the final flush at stop takes only what remains. The worker pastes in sequence order.
- **Hotkey during processing**: ends listening at once (mic off, stop chime). Queued segments still paste unless cancelled (owner question 3). The coordinator stays `Processing` until the worker drains, so a new session cannot start on top.
- **Cancel** (`utils.rs:221-246`): it must also clear the worker queue and bump the cancel generation. `deliver_capture` already checks `was_cancelled_since` at each step.
- **Pasting into the wrong window**: speech goes wherever focus is when the segment finishes. This is the main hands-free risk, especially with "send". Option: record the foreground window at speech onset and skip the paste if it changed (owner question 6).
- **Model unload "Immediately"**: would reload the model per segment, so the session must suppress `maybe_unload_immediately` (`managers/transcription.rs:504-517`) until it ends.
- **`mute_while_recording`**: would mute system audio for the whole session (`managers/audio.rs:865`).
- **Media playback**: speakers playing speech near the mic get transcribed. The safe default is to note it. A guard could skip segments while media plays (unverified how to detect).
- **Idle cost**: mic stream open, plus Silero on 1 thread per 32 ms frame (or Earshot), plus segments decoded only after speech. Idle CPU and RAM are not measured yet and are part of the test plan.
- **History growth**: one WAV and one entry per segment (existing retention settings apply, `settings.rs:475-477`).
- **"Send" as its own segment**: a lone "send" already presses the submit key without pasting (task 01). That is correct, but it is now one pause away from the text it submits.

## 6. Test plan
**Unit** (`cargo test`):
- Segmenter state machine.
- Sink segmenting with the fake VAD: no samples lost across cuts, sum of segment lengths equals the emitted samples.
- Rules `control` phrases and the near-miss phrases that must not trigger.
- Coordinator `EndSession` in each stage.
- `undo_plan` decisions.
- Settings defaults.

**Manual** (dev build, then `docs/TEST-PLAN.md` apps):
1. Three sentences with 2 s pauses produce three pastes, in order, with none missing.
2. A short pause under 1 s inside a sentence produces one paste.
3. "Sounds good. [pause] send." pastes, then presses Enter.
4. Toggle mid-sentence: the partial sentence pastes and the mic goes off.
5. Cancel mid-segment: nothing more pastes.
6. Idle timeout ends the session with a chime.
7. Keyboard typing near the mic produces no pastes.
8. Task Manager shows Handy CPU and RAM idle in a session against an idle normal Handy.
9. "Scratch that" in Notepad, VS Code and the WhatsApp Web box; it refuses after a send.

## 7. Wake word (later phase; nothing below is benchmarked)
1. **VAD-gated ASR keyword**: run the already-loaded ASR only on VAD speech and match a phrase ("hey handy") in the text.
   - No new dependency.
   - Alternatively, a small second model: `moonshine-streaming-tiny`, MIT, 44M params, Q8_0 50 MB per the catalog.
   - Open questions: false accepts in normal speech, latency, and RAM with two models resident.
2. **openWakeWord**: code Apache-2.0; licence of the pre-trained model weights *unverified*; size *unverified*.
   - Needs an ONNX or TFLite runtime, which Handy no longer ships (no `ort` in `Cargo.toml`), so it adds a dependency.
3. **sherpa-onnx keyword spotter**: Apache-2.0, open-vocabulary keywords; model size *unverified*; same ONNX-runtime cost.
4. **Porcupine (Picovoice)**: proprietary, needs an AccessKey. The licence fits poorly with an open-source, offline goal. Offline behaviour after activation is *unverified*.

Related: `smart-turn-v3.2` (BSD-2-Clause, Q8_0 10.7 MB) could replace the fixed silence timer with end-of-turn detection. Whether transcribe-cpp 0.6 exposes a turn API is *unverified*.

## 8. Safety and UX: always know when the mic is live
- **Existing hooks**:
  - Tray `TrayIconState::{Idle, Recording, Transcribing}` (`tray.rs:41-45`).
  - Overlay `show_recording_overlay` / `show_streaming_overlay` / `show_transcribing_overlay` / `hide_recording_overlay` (`overlay.rs:654-669`, `:781`) and `emit_recording_ready` (`:639`).
  - Chimes `SoundType::{Start, Stop}` (`audio_feedback.rs:13-16`).
  - The cancel shortcut, registered only while recording (`shortcut/mod.rs:73-83`).
- **Needed**:
  - The overlay stays visible for the whole session, and a session is refused if `overlay_style` is `None`.
  - A "listening" state distinct from "transcribing segment n".
  - A chime on every session end, whether hotkey, voice, idle timeout or error.
  - Tray tooltip "Listening (session)".
  - Windows' own mic-in-use icon appears while the stream is open (OS behaviour; not verified on this machine).

## 9. Open questions for the owner
1. Pause length: is about 1.2 s of silence right for ending an utterance, or do you prefer longer?
2. Hotkey: should session mode apply only with Toggle activation, or with HoldOrToggle (tap = session, hold = one utterance)?
3. When you end a session while segments are still transcribing: paste them, or drop them?
4. "Pause listening": should it turn the mic off (same as stop), or keep transcribing to catch "resume listening" (mic stays live)?
5. Spacing: insert a space between consecutive segments (`append_trailing_space`), or rely on the rules engine?
6. Focus guard: skip a paste if the foreground window changed since you started speaking?
7. Command wording: "stop listening", "pause listening", "scratch that", or other phrases?
8. Idle timeout: is 120 s right, and should it end silently or with a chime?
9. Do you want live text in the overlay per segment in v1, or is batch per segment enough?
