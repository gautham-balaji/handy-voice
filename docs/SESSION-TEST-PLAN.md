# Manual test plan: hands-free session mode

You run this by voice, in the dev build. One toggle press starts a session; every pause of about 1.2 s
pastes what you said; the next press (or saying "stop listening") ends it.

## SAFETY, read first
- **Never test "send" with a real contact.** For send tests use only the WhatsApp Web chat with
  YOURSELF ("Message yourself"), a NEW Claude desktop chat, or a VS Code editor tab.
- **Do NOT use the VS Code terminal** (or any terminal). A pasted newline or Enter there runs the line.
- A live session types into whatever window has focus. Keep the target window focused while you speak;
  the focus guard (on by default) holds back an utterance if focus moved after you started speaking it.

## Enable
1. Quit Handy: tray icon, right-click, Quit. (The scripts refuse while handy.exe runs.)
2. In `handy-upstream`: `powershell -ExecutionPolicy Bypass -File voice\scripts\voice-rules.ps1 -On`
3. `powershell -ExecutionPolicy Bypass -File voice\scripts\voice-rules.ps1 -Session -On`
   If it warns that activation is not Toggle, do step 5b.
4. Make sure Handy is still quit (no handy.exe in Task Manager).
5. In `handy-upstream`: `bun tauri dev`.
   - 5b. If step 3 warned: in the dev build's settings, set the shortcut **Activation to Toggle**. If the
     next press still does a normal single recording, quit the dev build and run `bun tauri dev` again.
6. Toggle hotkey: Left Ctrl + Left Shift. Keep the `bun tauri dev` console visible. Session lines start
   with "Session".

To turn it off again: quit the dev build, then `voice\scripts\voice-rules.ps1 -Session -Off`.

## Cases
Use a new, empty VS Code editor tab (File > New Text File) unless a case names another app.
"Pause" means stay silent for about 2 seconds.

### A. Indicator
| # | Do | Expected |
|---|----|----------|
| 1 | In settings set Overlay to **None** and turn **Audio feedback off**. Press the hotkey once. | Overlay pill appears and a start beep plays anyway. |
| 2 | Press the hotkey again. | A **different** end beep, the overlay shows "transcribing" briefly, then hides. |
| 3 | Repeat 1-2 with Overlay and Audio feedback back on. | Same. |
| 4 | During a session, say three sentences with pauses. | No beep per sentence; only the start and end beeps. |

### B. Order, spacing, pauses (VS Code editor)
| # | Say | Expected |
|---|-----|----------|
| 5 | "This is one." pause "This is two." pause "This is three." then press the hotkey | `This is one. This is two. This is three.` Three pastes, in order, single spaces, none missing. |
| 6 | "I think," [short breath, under 1 s] "we should go now." pause | ONE paste (a pause under about 1 s does not split). |
| 7 | "First thought." [silent about 1.5 s] "Second thought." pause | TWO pastes, `First thought. Second thought.` |
| 8 | (voice rules on) "Shopping list." pause "Bullet point milk." pause "Bullet point eggs." pause | `Shopping list.` then `- milk` and `- eggs` each on its own line. |
| 9 | Say nothing; type on the keyboard for 10 s, cough once, tap the desk. | Nothing pasted. History shows no new entries for them. |

### C. Focus guard (on by default)
| # | Do | Expected |
|---|----|----------|
| 10 | Start a session in VS Code. Start saying "This should not be pasted anywhere." and, while still speaking, click into Notepad. Then stay silent. | Nothing pasted in either window, no Enter. A paste-failed notice says the focused window changed. The text is in History. The overlay returns to the recording pill after about 4 s, and the session keeps listening. |
| 11 | Still in the session, with Notepad focused BEFORE you start speaking, say "Pasted in Notepad." pause | Pasted into Notepad (focus is checked from when you start speaking). |

### D. Ending and cancel
| # | Do | Expected |
|---|----|----------|
| 12 | Say a long sentence and press the hotkey within a second of finishing it. | End beep right away, then the sentence still pastes, then the overlay hides. |
| 13 | "Alpha one." [silent about 1.5 s] "Bravo two." and press the hotkey right after "two". | Both paste, in order (`Alpha one. Bravo two.`), then the session ends. |
| 14 | End a session and press the hotkey again at once (two quick presses). | The first session's text pastes once (no double paste). Then a new session starts with a start beep. |
| 15 | Mid-sentence, press the cancel key (Escape). | End beep, overlay hides, nothing more is pasted (not the sentence you were saying). |

### E. Unchanged behavior
| # | Do | Expected |
|---|----|----------|
| 16 | Set Activation to **Push-to-talk**: hold the hotkey, speak, release. Then **Hold-or-toggle**: hold, speak, release. | Exactly as before: one recording, one paste; no session, no session beeps. Set Activation back to Toggle after. |
| 17 | Quit the dev build, run `voice\scripts\voice-rules.ps1 -Session -Off`, start `bun tauri dev`, then toggle-dictate a sentence. | Exactly as before session mode: one recording per press, pasted at the second press. Turn it back on with `-Session -On` (dev build quit first). |
| 18 | Set Model unload to **Immediately**. Start a session and say three sentences with pauses. | Utterances 2 and 3 paste as quickly as the first (no model reload between them). The console shows no "Immediately unloading model" between utterances, and one after the session ends. |

### F. "Send" (voice rules on): ONLY WhatsApp Web message-yourself chat, a NEW Claude desktop chat, or the VS Code editor
| # | Say | Expected |
|---|-----|----------|
| 19 | "Sounds good. Send." pause | `Sounds good.` pasted, then Enter (message sent; in the VS Code editor Enter is just a new line). |
| 20 | "Sounds good." pause "Send." pause | The first pastes; the second presses Enter only, without pasting anything. |
| 21 | After 19 or 20, say "Next message." pause | The new message starts without a leading space. |

### G. "Stop listening"
| # | Say | Expected |
|---|-----|----------|
| 22 | "Stop listening." | End beep; nothing pasted; overlay hides; Windows' microphone-in-use icon goes away. |
| 23 | "Thanks. Stop listening." | `Thanks.` pasted, then the session ends (end beep). |
| 24 | "I will stop listening to music." pause | Pasted as text; the session keeps listening. |
| 25 | Quit the dev build, run `voice\scripts\voice-rules.ps1 -Off`, start `bun tauri dev`. In a session say "Hello new line world. Stop listening." | `Hello new line world.` pasted literally (no formatting with rules off), then the session ends. Turn rules back on with `-On` afterwards. |
| 26 | "Stop listening." and keep talking right after it, before the end beep. | Nothing after "stop listening" is pasted. |

### H. Idle cost
| # | Do | Expected / record |
|---|----|-------------------|
| 27 | Start a session and stay silent for 5 minutes. | The session stays open (there is no timeout by default) and the overlay stays visible. Record handy.exe CPU % and RAM in Task Manager at 0, 1 and 5 minutes. |
| 28 | For comparison: end the session and leave Handy idle for 1 minute. | Record handy.exe CPU % and RAM. |

The safety timeout (`session_safety_timeout_s`) is off by default and has no script switch. It is not part of
this run.

## Record results here
| # | App | Pass / Fail | Notes (exact wrong transcript, delay, anything odd) |
|---|-----|-------------|-----------------------------------------------------|
| 1 | | | |
| 2 | | | |
| 3 | | | |
| 4 | | | |
| 5 | | | |
| 6 | | | |
| 7 | | | |
| 8 | | | |
| 9 | | | |
| 10 | | | |
| 11 | | | |
| 12 | | | |
| 13 | | | |
| 14 | | | |
| 15 | | | |
| 16 | | | |
| 17 | | | |
| 18 | | | |
| 19 | | | |
| 20 | | | |
| 21 | | | |
| 22 | | | |
| 23 | | | |
| 24 | | | |
| 25 | | | |
| 26 | | | |
| 27 | | | CPU % / RAM at 0, 1, 5 min: |
| 28 | | | CPU % / RAM: |

If something fails, copy the "Session ..." lines from the `bun tauri dev` console around it into Notes.
