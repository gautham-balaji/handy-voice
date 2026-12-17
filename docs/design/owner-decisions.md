# Owner decisions (Gautham) — session mode

Recorded 2026-12-17. These answer the open questions in task 04; treat them as requirements.

1. End-of-utterance pause: start with 1200 ms of silence (tunable setting; user rarely pauses long).
2. Ending a session: spoken "stop listening" must end the session by hand-free voice command. Implement as an
   internal session-end signal from the voice-rules engine (a `control` result that is never pasted), not by
   simulating the hotkey. The hotkey must still work as a manual start/stop.
3. No default idle timeout (a 30 s timeout is wasteful). Allow an OPTIONAL long safety timeout setting
   (default off) so a forgotten live mic can be closed; ask the owner before enabling any default.
4. Mic indicator: visible overlay when a session starts and ends/while live, PLUS a short beep on start and
   a different beep on end. Reuse Handy's existing overlay and audio-feedback code where possible.
5. Voice-started sessions (wake word): wanted eventually, NOT in the first build. Evaluate cost on this
   laptop (16 GB RAM, i7-1355U, no GPU) before committing; the prefix word is not chosen yet.
6. "Scratch that" (undo last paste) wanted as a later command.

## Answers to the open questions in session-mode.md section 9 (recorded 2026-12-18; owner may veto)
7. Hotkey: session mode with Toggle activation only in the first build. Hold-to-talk keeps its current
   single-utterance behavior and must be unchanged.
8. Ending a session while utterances are still transcribing: paste them (never lose finished speech), in order,
   then end.
9. Spacing: the session worker puts one space between consecutive utterances, unless the previous text ended with
   a newline or the next starts with a newline or bullet marker. Make it a pure function with unit tests.
10. Focus guard: ON by default (setting `session_focus_guard`, default true). If the foreground window changed
    since that utterance started, do NOT paste and do NOT press Enter; raise a notice and keep the text in
    history. Never press Enter in a different window than the one the speech started in.
11. Live overlay text: not in v1; transcribe each utterance when it ends.
12. Session beeps play even if audio feedback is off, and the session overlay shows even when overlay style is
    None (they are the mic-is-live cue). Yes.
13. "Pause listening" and "scratch that": later, not in the first build. Keep the phrase "stop listening".
