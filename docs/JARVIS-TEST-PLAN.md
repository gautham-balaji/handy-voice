# Manual test plan: "Jarvis" voice commands

You run this by voice, in the dev build. A sentence that starts with "Jarvis" followed by a known command
(scroll, new tab, close tab, switch window, press a key, stop) runs the command and pastes nothing.
"Jarvis" alone arms the next utterance for 4 s.

Paths assume the fork is checked out at `handy-upstream`, next to this `docs` folder. Run the commands from the
`handy-voice` folder unless a step says otherwise.

## SAFETY, read first
Jarvis sends **real keystrokes and mouse-wheel events** to your desktop.

- **Test only in a NEW Notepad window and a blank, throwaway browser tab or window.** Never in a real chat,
  never in any terminal (VS Code's included), and never with unsaved work open in any app.
- **Keep one hand near the mouse.** The wheel scrolls the window under the pointer, not the focused one.
- **To abort:** say "stop listening" or press the toggle hotkey (Left Ctrl + Left Shift). The real Escape key
  still cancels a recording or session as before.
- **To turn Jarvis off:** quit Handy, then
  `powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Jarvis -Off`
- Stop at the first surprise and write it down before going on.

## Beeps
Both play even with Handy's audio feedback off.
- **Arm beep:** a short, high tone (880 Hz, 250 ms). You hear it after "Jarvis" alone. It does not depend on
  your Windows sound scheme.
- **Error beep:** the Windows "Critical Stop" sound. You hear it when a command is swallowed, blocked or
  rate-limited. If your sound scheme is "No sounds", you will not hear it.

With Handy's "Mute while recording" on, a session mutes the system and both beeps are silent.

## 1. Enable
1. Quit Handy: tray icon, right-click, Quit. The scripts refuse to run while handy.exe is running.
2. `powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Jarvis -On`
   It warns that Jarvis sends real keystrokes. That warning is expected.
3. Leave session mode **off** for Part 1:
   `powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Session -Off`
4. Make sure Handy is still quit (no handy.exe in Task Manager).
5. In `handy-upstream`, run `bun tauri dev`. Keep its console visible.
6. In the dev build's settings, check that **Mute while recording** is off. If it is on, the beeps are silent
   during a session.
7. Open the test windows:
   - Notepad window A: about 100 lines of filler text (paste any text several times);
   - Notepad window B: empty;
   - a separate, throwaway browser window with one long page (for example a long Wikipedia article).

Voice rules can be on or off; Jarvis does not depend on them. With rules on, text that gets pasted is formatted
as usual.

## Cases
Run the cases twice, in the order below:
- **Part 1: single recording, session mode off.** Press the hotkey, say the words, press the hotkey again.
  The command runs once the words are transcribed.
- **Part 2: session mode on.** Commands are spoken inside a live session.

"Pause" means stay silent for about 2 seconds. "Nothing pasted" means no text appears anywhere.

### Part 1: single recording (session mode off)

#### Scroll down / up (case 2)
| # | Do | Expected |
|---|----|----------|
| 1 | Park the mouse over the long browser page. Say "Jarvis scroll down". | The page scrolls down a few lines (5 wheel notches). Nothing pasted. |
| 2 | Same spot: "Jarvis scroll up a lot". | It scrolls up a long way (15 notches). |
| 3 | Click into Notepad B, then park the mouse over Notepad A without clicking. Say "Jarvis scroll down a little". | **Notepad A** scrolls (2 notches): the wheel follows the pointer. Nothing is typed into B. |

#### New tab (case 3)
| # | Do | Expected |
|---|----|----------|
| 4 | Click into the throwaway browser window. "Jarvis new tab". | A new, empty tab opens. Nothing pasted. |

#### Close tab: throwaway browser window only (case 4)
| # | Do | Expected |
|---|----|----------|
| 5 | With the new tab from row 4 active, say "Jarvis close tab". | That tab closes. Only that one. |

#### Switch window (case 5)
| # | Do | Expected |
|---|----|----------|
| 6 | Click into Notepad A, then into Notepad B. "Jarvis switch window". | Notepad A comes to the front (the window used most recently). The Handy overlay is not picked. The Alt+Tab switcher does not stay open. |

#### Press keys in Notepad (case 6)
Click into Notepad B and type `abc` on the keyboard first.

| # | Say | Expected |
|---|-----|----------|
| 7 | "Jarvis press enter" | One new line. Nothing pasted. |
| 8 | "Jarvis press backspace" | The new line is removed. |
| 9 | "Jarvis press home" | The cursor goes to the start of the line. |
| 10 | "Jarvis press end", then "Jarvis press tab" | The cursor goes to the end, then a tab is inserted. |
| 11 | "Jarvis press left arrow", then "Jarvis press up arrow" | The cursor moves left one character, then up one line (or stays put on the first line). |
| 12 | "Jarvis press escape" | Nothing visible happens in Notepad. Nothing pasted. |
| 13 | In Notepad A: "Jarvis press page down please". | One page down. "please" does not stop the command. |

#### "Jarvis" alone, then the command (case 7)
Mouse over the long browser page.

| # | Do | Expected |
|---|----|----------|
| 14 | Record just "Jarvis". | Arm beep. Nothing pasted. |
| 15 | Within 4 s of that beep, start the next recording: "scroll down". | It scrolls. Nothing pasted. (The 4 s count from the arm beep to your next hotkey press.) |
| 16 | Record "Jarvis" again. Wait 6 s after the beep, then record "scroll down". | `Scroll down.` is **pasted as text** (into the focused window). Nothing scrolls. |
| 17 | Look at the transcript of row 15 in History. | Write down whether the arm beep shows up in it (an extra word at the start). |

#### Short vs long sentences starting with Jarvis (case 8)
Notepad B focused.

| # | Say | Expected |
|---|-----|----------|
| 18 | "Jarvis is my favourite character" (4 words after Jarvis) | Error beep, nothing pasted. The text is in History. |
| 19 | "Jarvis open the door" | Error beep, nothing pasted. |
| 20 | "Jarvis is my favourite character in films" (6 words after Jarvis) | Pasted as text. No beep. |

#### Jarvis in the middle (case 9)
Notepad B focused.

| # | Say | Expected |
|---|-----|----------|
| 21 | "Sounds good. Jarvis new tab." | Pasted as text. No new tab. |
| 22 | "I told Jarvis about the trip." | Pasted as text. |

#### Right after releasing the hotkey (case 11)
Notepad B focused.

| # | Do | Expected |
|---|----|----------|
| 23 | Record "Jarvis press enter" and release Left Ctrl + Left Shift normally at the second press. | One plain new line. |
| 24 | Record "Jarvis press enter", but at the second press **keep holding** Left Ctrl + Left Shift for 3 s. | Error beep. **No** new line, and nothing else happens (no Ctrl+Shift+Enter). |

Focus guard: single recordings have none. Note 2.2 defines the guard for sessions only, so case 12 is in Part 2.

#### Elevated (administrator) window (case 14)
Open Notepad as administrator: Start, type "notepad", choose "Run as administrator". If Windows does not
offer that, mark rows 25-26 N/A.

| # | Do | Expected |
|---|----|----------|
| 25 | Click into the administrator Notepad. "Jarvis press enter". | No new line. Error beep and a "Can't Paste into Admin Apps" notice (no beep is also an acceptable refusal). |
| 26 | Click into Notepad B, park the mouse over the administrator Notepad: "Jarvis scroll down". | It does not scroll. Error beep and the same notice. |

Close the administrator Notepad afterwards.

#### "Jarvis stop" (case 15)
| # | Say | Expected |
|---|-----|----------|
| 27 | "Jarvis stop" | Nothing visible happens: no beep, nothing pasted. Typing on the keyboard afterwards is normal (no Ctrl, Shift or Alt stuck). |

### Part 2: session mode on
1. Quit the dev build.
2. Run `powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Session -On`.
   If it warns that activation is not Toggle, set the shortcut's **Activation to Toggle** in the dev build.
3. In `handy-upstream`, run `bun tauri dev`.
4. Press the hotkey once to start a session.

Session lines in the console start with "Session".

#### Repeat of cases 2-7 inside one session
| # | Say (with a pause after each) | Expected |
|---|-------------------------------|----------|
| 28 | Mouse over the long page: "Jarvis scroll down." | It scrolls. Nothing pasted. The session keeps listening. |
| 29 | Browser focused: "Jarvis new tab." then "Jarvis close tab." | A tab opens, then that tab closes. |
| 30 | Notepad B focused: "Jarvis press enter." then "Next words here." | A new line, then `Next words here.` with **no leading space**. |
| 31 | "Jarvis." pause "scroll down." (mouse over the page) | Arm beep, then it scrolls: the arm carries across the cut. |
| 32 | "Jarvis." stay silent 6 s, then "scroll down." | `Scroll down.` pasted as text. |

#### Escape during a session (case 10)
| # | Say | Expected |
|---|-----|----------|
| 33 | Notepad B focused: "Jarvis press escape." pause "Still listening." pause | The session does **not** end: no end beep, the overlay stays, and `Still listening.` is pasted. |

#### Focus changed mid-sentence (case 12)
| # | Do | Expected |
|---|----|----------|
| 34 | Focus Notepad A. Start saying "Jarvis press enter" and, while still speaking, click into Notepad B. Then stay silent. | No new line in either window. Error beep and a "Failed to Paste Text" notice saying the focused window changed. The session keeps listening. |
| 35 | Focus Notepad B. Start saying "Jarvis scroll down" and, while still speaking, click into the browser window and leave the mouse over the long page. | It scrolls: scroll is allowed after a focus change. |
| 36 | Start saying "Jarvis switch window" and click into the other Notepad while speaking. | It switches: switch window is allowed after a focus change. |

#### Rate limit (case 13)
| # | Do | Expected |
|---|----|----------|
| 37 | Mouse over the long page. Say "Jarvis scroll down." 12 times, with the shortest pause that still splits them (about 1.5 s). | The limit for scrolling is 10 per 10 s and 30 commands per minute. At one utterance every 2-3 s a single speaker cannot reach it, so **all 12 should scroll with no error beep**. Write down how many scrolled and which one beeped, if any. The limit itself is covered by unit tests. |

#### "Jarvis stop" in a session (case 15)
| # | Say | Expected |
|---|-----|----------|
| 38 | Notepad B focused: "Jarvis stop." pause "After stop." pause | No beep. The session keeps listening, and `After stop.` is pasted. |

#### A command, then "stop listening" (case 16)
| # | Say | Expected |
|---|-----|----------|
| 39 | Mouse over the page: "Jarvis scroll down. Stop listening." | It scrolls, then the session ends (end beep, the overlay hides). Nothing pasted. |

#### Jarvis off (case 17)
1. Quit the dev build.
2. Run `powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Jarvis -Off`.
3. In `handy-upstream`, run `bun tauri dev`.

Notepad B focused.

| # | Do | Expected |
|---|----|----------|
| 40 | In a session: "Jarvis scroll down." pause "Jarvis." pause "Jarvis press escape." pause, then press the hotkey. | All three are **pasted as text**: no scroll, no beeps, and the session does not end on the escape sentence. |
| 41 | Quit the dev build, run `voice-rules.ps1 -Session -Off`, start `bun tauri dev` again. Record "Jarvis new tab". | `Jarvis new tab.` pasted as text. No tab. Exactly as before Jarvis existed. |

#### After everything
| # | Do | Expected |
|---|----|----------|
| 42 | Type normally in Notepad, then use the toggle hotkey for a normal dictation. | No stuck Ctrl, Shift or Alt. The hotkey starts and stops recording as before. |

Jarvis is now off again. Turn session mode back on with `-Session -On` if you want it.

## Record results here
| # | Pass / Fail | Notes (exact wrong transcript, what moved, which beep, anything odd) |
|---|-------------|----------------------------------------------------------------------|
| 1 | | |
| 2 | | |
| 3 | | |
| 4 | | |
| 5 | | |
| 6 | | |
| 7 | | |
| 8 | | |
| 9 | | |
| 10 | | |
| 11 | | |
| 12 | | |
| 13 | | |
| 14 | | |
| 15 | | |
| 16 | | |
| 17 | | Arm beep in the transcript? |
| 18 | | |
| 19 | | |
| 20 | | |
| 21 | | |
| 22 | | |
| 23 | | |
| 24 | | |
| 25 | | |
| 26 | | |
| 27 | | |
| 28 | | |
| 29 | | |
| 30 | | |
| 31 | | |
| 32 | | |
| 33 | | |
| 34 | | |
| 35 | | |
| 36 | | |
| 37 | | How many scrolled / which beeped: |
| 38 | | |
| 39 | | |
| 40 | | |
| 41 | | |
| 42 | | |

## What to paste back
1. The results table above.
2. The output of:
   `python handy-upstream\voice\scripts\history_peek.py --last 300`
   It reads your real History, but it prints only ids, times, counts, and the first eight words of utterances
   that start with a wake-like name (section D). Read it before you paste it, and remove anything private.
3. For any failure, the console lines from `bun tauri dev` around it, especially lines containing `jarvis`,
   `shortcut_ignored` or `Session`. If no `jarvis` lines appear at all, say so (they are debug-level).

## Results
- **2026-12-19:** the owner ran Part 1 (single recording) and Part 2 (session mode). All cases behaved as
  expected, except the arm beep: it was silent. It was then the Windows "Default Beep", which has no sound in
  the owner's sound scheme; the error beep ("Critical Stop") was heard. The arm beep is now a tone that does not
  depend on the sound scheme.
- [ ] **Retest the arm beep** in the dev build with this fix: record "Jarvis" alone (rows 14 and 31) and check that
  the tone is heard.
