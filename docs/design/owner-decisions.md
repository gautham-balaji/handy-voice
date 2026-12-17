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
