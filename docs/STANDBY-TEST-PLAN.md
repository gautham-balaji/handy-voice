# Manual test plan: hands-free standby ("Hey Jarvis")

You run this by voice, in the dev build. In standby, Handy keeps the microphone open while nobody dictates. "Hey
Jarvis" starts a dictation session, "Jarvis, scroll down" and a few other safe commands run directly, and everything
else is discarded.

Paths assume the fork is checked out at `handy-upstream`, next to this `docs` folder. Run the commands from the
`handy-voice` folder unless a step says otherwise. The design is in
`handy-upstream\voice\docs\design\standby-wake.md` ("the note").

The checks for battery, lock, sleep, other apps and fullscreen have so far only run against fakes in unit tests. Part
7 is their first run on a real computer.

## SAFETY, read first

Standby listens **without a hotkey**. A false "Hey Jarvis" starts a session that pastes what it hears into the focused
window, and Jarvis sends **real keystrokes and mouse-wheel events**.

- **Test only in new Notepad windows and a blank, throwaway browser tab.** Never in a terminal (VS Code's included),
  never in a real chat, and never in a call with real contacts.
- **Have no unsaved work open** in any app.
- **Keep one hand near the mouse.** The wheel scrolls the window under the pointer, not the focused one.
- **The off switch is the tray item:** right-click the Handy tray icon and click **Standby** (the check mark goes
  away). Saying "Jarvis, stop listening" also pauses it. Inside a session, say "stop listening" or press the hotkey
  (Left Ctrl + Left Shift) first.
- **To turn standby off for good,** quit Handy (tray icon, right-click, Quit), then run:
  `powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Standby -Off`
- **Do not say anything private near the laptop** during a session: a session saves to Handy's history as usual.
- Stop at the first surprise and write it down before going on.

## What you see and hear

| State         | Pill                                | Tray icon      | Tray tooltip                          | "Standby" item | Windows microphone icon |
| ------------- | ----------------------------------- | -------------- | ------------------------------------- | -------------- | ----------------------- |
| **Listening** | "Standby", with a dot that is still | recording icon | `Standby: listening for "Hey Jarvis"` | checked        | shown                   |
| **Paused**    | none                                | normal icon    | `Standby paused`                      | not checked    | gone                    |

This table assumes that Handy's always-on microphone is off. With it on, the microphone stays open while standby is
paused.

| Sound            | Meaning                                                                        |
| ---------------- | ------------------------------------------------------------------------------ |
| **Rising tone**  | two notes going up: standby listens, or listens again                          |
| **Falling tone** | two notes going down: you paused standby, or the microphone failed             |
| **Arm beep**     | one high note, 250 ms: "Jarvis" was heard, the next utterance can be a command |
| **Error tone**   | one low note, 400 ms: a command in standby was refused or not understood       |
| Start / end beep | the sounds of a session, as in session mode                                    |

None of the four tones depends on the Windows sound scheme.

## Setup

1. Quit Handy: tray icon, right-click, Quit. The scripts refuse to run while handy.exe is running.
2. Turn on Jarvis commands, then standby:

   ```powershell
   powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Jarvis -On
   powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Standby -On
   ```

   Both print warnings. They are expected.

3. Turn on voice rules and session mode too. Rows 8 and 22 compare a session started by voice with one started by
   hotkey:

   ```powershell
   powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -On
   powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\voice-rules.ps1 -Session -On
   ```

4. Plug in the charger and close every app that records (Teams, Zoom, Discord, a noise-cancelling tool).
5. In `handy-upstream`, run `bun tauri dev`. Keep its console visible. Standby lines in it start with `standby`.
6. In the dev build's settings, check that **Shortcut Behavior** is Toggle, **Auto Submit** is Off and **Mute While
   Recording** (Debug settings, Ctrl+Shift+D) is off. With Mute While Recording on, a session mutes its own beeps.
7. Open the test windows:
   - Notepad window A: about 200 lines of filler text (paste any text several times);
   - Notepad window B: empty;
   - a separate browser window with blank, throwaway tabs.

**After the test,** quit the dev build and run this in `handy-upstream`. The dev build rewrites that file with noise
that must not be committed:

```powershell
git checkout -- src/bindings.ts
```

## Cases

"Pause" means stay silent for about 2 seconds. Standby reacts about a second after you stop speaking. "Nothing
pasted" means no text appears anywhere.

### Part 1: the indicators

| #   | Do                                                                 | Expected                                                                                                                         | Result |
| --- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- | ------ |
| 1   | Start the dev build and wait until the model is loaded.            | Rising tone. The pill, the tray icon, the tooltip, the checked item and the Windows microphone icon are as in "Listening" above. |        |
| 2   | In settings, set **Overlay** to None.                              | The "Standby" pill still shows. Set Overlay back afterwards.                                                                     |        |
| 3   | Click **Standby** in the tray menu, wait 5 s, then click it again. | First: falling tone, and everything as in "Paused" above. Then: rising tone, and everything as in "Listening".                   |        |

### Part 2: sessions started by voice

Click into Notepad B first.

| #   | Do                                                                                                                                  | Expected                                                                                                                       | Result |
| --- | ----------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ | ------ |
| 4   | Say "Hey Jarvis", wait for the start beep, then say "This is a test." Pause.                                                        | Start beep, and the recording overlay replaces the pill. `This is a test.` is pasted. "Hey Jarvis" is not.                     |        |
| 5   | Say "Stop listening."                                                                                                               | Nothing pasted. End beep, then the "Standby" pill is back, without another tone.                                               |        |
| 6   | Say "Hey Jarvis", but start saying "First words count" about half a second **before** the start beep. Pause, then "Stop listening." | The whole sentence is pasted, the first word included.                                                                         |        |
| 7   | Say "Hey Jarvis", wait for the beep, then say "Buy milk. Send." Pause.                                                              | The words are pasted, "send" included. **No Enter:** the cursor stays on the same line. End the session with "Stop listening." |        |
| 8   | For comparison, press the hotkey and say "Buy milk. Send." Pause, then press the hotkey.                                            | `Buy milk.` is pasted, then Enter: the cursor is on a new line. Afterwards the "Standby" pill is back.                         |        |
| 9   | Say "Hey Jarvis", then stay silent for 5 to 6 minutes.                                                                              | After about 300 s the end beep plays by itself, and the "Standby" pill is back. Write down the time.                           |        |

### Part 3: commands in standby

Standby must be listening (the pill shows). Do not start a session.

| #   | Do                                                                                           | Expected                                                                                       | Result |
| --- | -------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- | ------ |
| 10  | Park the mouse over Notepad A. Say "Jarvis, scroll down."                                    | Notepad A scrolls down. No sound, nothing pasted, and no session starts.                       |        |
| 11  | Click into the throwaway browser window, with a blank tab in front. Say "Jarvis, close tab." | **Error tone. The tab stays open.**                                                            |        |
| 12  | Click into Notepad B. Say "Jarvis, press enter."                                             | Error tone. No new line.                                                                       |        |
| 13  | Mouse over Notepad A. Say "Jarvis." Pause until the arm beep, then say "Scroll down."        | Arm beep, then it scrolls. (You have 4 s after "Jarvis".)                                      |        |
| 14  | Say "Scroll down." without "Jarvis".                                                         | Nothing happens: no scrolling, no sound, nothing pasted.                                       |        |
| 15  | Say "Hey Jarvis, how are you?"                                                               | Error tone. Nothing pasted, and no session starts.                                             |        |
| 16  | Say "Jarvis, stop listening."                                                                | Falling tone. Everything as in "Paused" above.                                                 |        |
| 17  | Still paused, say "Hey Jarvis", then "Jarvis, scroll down."                                  | Nothing happens.                                                                               |        |
| 18  | Still paused, press the hotkey, say "Paused test." and press the hotkey again.               | Dictation works as usual. **Standby stays paused** afterwards.                                 |        |
| 19  | Click **Standby** in the tray menu.                                                          | Rising tone, and everything as in "Listening". Only this click resumes, or a restart of Handy. |        |

### Part 4: the arm beep retest

Still open from `JARVIS-TEST-PLAN.md` (rows 14 and 31). The arm beep is now a 250 ms tone of 880 Hz.

| #   | Do                                                                                         | Expected                                                                                | Result |
| --- | ------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------- | ------ |
| 20  | Press the hotkey to start a session. Say "Jarvis." and stay silent. Then press the hotkey. | One high tone, clearly audible from its start. Nothing pasted. Is it too loud or quiet? |        |

### Part 5: dictation and settings in between

| #   | Do                                                                                                                                                                                               | Expected                                                                                                                      | Result |
| --- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- | ------ |
| 21  | Set **Shortcut Behavior** to Hold. Click into Notepad B, hold the hotkey, say "One recording." and release. Then set it back to Toggle.                                                          | The recording overlay replaces the pill, the text is pasted, and the pill is back a moment later, without a tone.             |        |
| 22  | Press the hotkey, say "First part." Pause, "Second part." Pause, then press the hotkey.                                                                                                          | A normal session: both parts are pasted. The end beep, then the pill is back, without another tone. "Hey Jarvis" works again. |        |
| 23  | While standby listens, choose another microphone in settings. Say "Hey Jarvis" into it, then "Stop listening." Without a second microphone, switch between "Default" and the microphone by name. | The pill goes away briefly and comes back, without a tone. "Hey Jarvis" starts a session with the new microphone.             |        |
| 24  | Switch back to your usual microphone while standby listens. Say "Hey Jarvis", then "Stop listening."                                                                                             | As in row 23.                                                                                                                 |        |

### Part 6: false triggers

Click into Notepad B and leave it focused, so that anything pasted by mistake lands there.

| #   | Do                                                                                                                                    | Expected                                                                                                                                                                                                          | Result |
| --- | ------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------ |
| 25  | Say "I said hey Jarvis to my phone."                                                                                                  | Nothing happens: no sound, no session, nothing pasted.                                                                                                                                                            |        |
| 26  | Talk for about 10 s without a break, with "hey Jarvis" somewhere in the middle.                                                       | Nothing happens.                                                                                                                                                                                                  |        |
| 27  | Talk for about 10 s, be quiet for 2 s, then say "Hey Jarvis." End it with "Stop listening."                                           | The long speech does nothing. "Hey Jarvis" starts a session.                                                                                                                                                      |        |
| 28  | Play a podcast at normal volume from the laptop speakers for 10 minutes. This can be the same run as the `podcast` measurement below. | 0 session starts and 0 commands. Nothing in Notepad. The pill stays.                                                                                                                                              |        |
| 29  | Play a video in which someone says "Jarvis" and "Hey Jarvis" (an Iron Man clip), with Notepad B still focused.                        | Write down what happens. A false start is possible here. If one happens, the start beep and the overlay must show it, and no Enter may follow. End it with "Stop listening."                                      |        |
| 30  | Open **History** in Handy.                                                                                                            | It has the words dictated in sessions and recordings, and **nothing said in standby**: not rows 25 and 26, not the podcast, not "Hey Jarvis". (A false start in row 29 is a session too, so its words are there.) |        |

### Part 7: automatic pauses

Standby must be listening before each row. An automatic pause starts 5 to 10 s after its cause. It is **silent**, except
when the microphone fails. Standby is back within 5 s of the end of the cause, with the rising tone, unless a row says
otherwise. The console names the cause, for example `standby state=paused reason=locked`.

| #   | Do                                                                                                                                                                                                                                        | Expected                                                                                                                                                                                                                                                      | Result |
| --- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------ |
| 31  | **Lock:** press Win+L, wait 20 s, unlock.                                                                                                                                                                                                 | No tone while locked. Within 5 s of unlocking: rising tone, pill back. Console: `reason=locked`.                                                                                                                                                              |        |
| 32  | **Charger, default:** unplug it, wait 15 s, plug it in.                                                                                                                                                                                   | Nothing changes. Standby keeps listening.                                                                                                                                                                                                                     |        |
| 33  | **Charger, with the key:** set `"standby_pause_on_battery": true` as described below this table. Unplug, wait 15 s, plug in. Remove the key.                                                                                              | Unplugged: paused in 5 to 10 s, silently (`reason=battery`). Plugged in: rising tone within 5 s.                                                                                                                                                              |        |
| 34  | **Another app records:** make Teams' test call, or record in Windows' Sound Recorder, for 20 s. Use the default microphone and no real contact. Then end it.                                                                              | Paused in 5 to 10 s, silently (`reason=mic_busy`). Rising tone within 5 s of the end. If it does not pause, write down the app.                                                                                                                               |        |
| 35  | **Fullscreen slideshow:** run a PowerPoint slideshow for 20 s, then end it.                                                                                                                                                               | If Windows reports presentation mode: paused in 5 to 10 s, silently (`reason=fullscreen`), then rising tone within 5 s of the end. **It is not known whether Windows does that for a slideshow** (assumption 14 in the note), so write down what happens.     |        |
| 36  | **Fullscreen game,** if you have one: run it in exclusive fullscreen for 20 s, then leave it.                                                                                                                                             | As in row 35. A borderless window is probably not noticed.                                                                                                                                                                                                    |        |
| 37  | **Unplug the USB microphone** or headset that standby uses, while the built-in microphone stays enabled.                                                                                                                                  | Falling tone and the pill goes within about 5 s (`reason=mic_error`). A few seconds later: rising tone and the pill, now with the default microphone. No notice. Handy keeps that one as the selected microphone: choose your own again after plugging it in. |        |
| 38  | **No microphone at all:** disable every input device (Windows Settings > System > Sound), wait 2 minutes, then enable them again.                                                                                                         | One falling tone. After about 40 to 55 s **one** notice about the microphone. No more sounds or notices after that. After enabling: rising tone within 5 minutes, or at once if you click **Standby** in the tray menu. The notice goes.                      |        |
| 39  | **Microphone privacy:** quit the dev build. In Windows Settings > Privacy & security > Microphone, turn off access for desktop apps. Start the dev build and wait 2 minutes. Turn access on again and click **Standby** in the tray menu. | One notice: "Microphone Access Denied" at once, or "Microphone Is Silent" after about a minute. Write down which. One falling tone, standby is paused, and nothing repeats. After the click: rising tone.                                                     |        |
| 40  | **Sleep:** put the laptop to sleep for more than a minute, then wake and unlock it.                                                                                                                                                       | Within about 10 s of unlocking: rising tone and the pill. "Hey Jarvis" works.                                                                                                                                                                                 |        |
| 41  | **Your own pause wins:** say "Jarvis, stop listening", press Win+L, wait 20 s, unlock, wait 10 s.                                                                                                                                         | Falling tone when you say it. After unlocking it **stays paused**, without a tone, until you click **Standby** in the tray menu.                                                                                                                              |        |

**The key for row 33** goes into `%APPDATA%\com.pais.handy\voice-rules.json`. No restart is needed. Open it with
`notepad "$env:APPDATA\com.pais.handy\voice-rules.json"`. If the file does not exist, create it with exactly the text
below. If it exists, only add the key to it and keep the rest.

```json
{ "standby_pause_on_battery": true }
```

### Part 8: Jarvis off, and standby off

| #   | Do                                                                                                                                                                                                         | Expected                                                                                                                                         | Result |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ------ |
| 42  | Quit the dev build. Run `voice-rules.ps1 -Jarvis -Off` (the full command is as in Setup). Start the dev build. Mouse over Notepad A: "Jarvis, scroll down", "Jarvis", "Hey Jarvis", then "Stop listening." | The first two do nothing, without a sound. "Hey Jarvis" still starts a session.                                                                  |        |
| 43  | Quit the dev build. Run `voice-rules.ps1 -Standby -Off`. Start the dev build. Say "Hey Jarvis."                                                                                                            | As before standby existed: no pill, no "Standby" item in the tray menu, the normal icon, no Windows microphone icon while idle. Nothing happens. |        |
| 44  | Press the hotkey, say a sentence, press the hotkey.                                                                                                                                                        | Dictation works as before. No pill afterwards.                                                                                                   |        |

Then quit the dev build and discard the `src/bindings.ts` noise (see Setup). Turn Jarvis and standby on again if you
want them.

## Measurement

What standby costs is measured with `handy-upstream\voice\scripts\standby-cost.ps1`. It only reads CPU, memory and
battery values of the running Handy, and it starts and stops nothing. The plan is section 8 of the note.

- **The release build counts** for the thresholds (`docs/BUILDING.md`, section 3). The dev build is slower, so its
  numbers are an upper limit.
- Plug in the charger, focus an empty Notepad window, close other apps and do not use the laptop during a run.
- Set **Unload Model** to Never for the `baseline` run, so that the model stays loaded. Set it back afterwards.

Start each run in a separate PowerShell window, from the `handy-voice` folder. Each takes 10 minutes:

```powershell
powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\standby-cost.ps1 -Label baseline -Minutes 10 -IntervalSeconds 5
powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\standby-cost.ps1 -Label silence -Minutes 10 -IntervalSeconds 5
powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\standby-cost.ps1 -Label podcast -Minutes 10 -IntervalSeconds 5
powershell -ExecutionPolicy Bypass -File handy-upstream\voice\scripts\standby-cost.ps1 -Label intermittent -Minutes 10 -IntervalSeconds 5
```

| Case           | What to do during the run                                                                                                       | Threshold (note 8.3)                                                                                               |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `baseline`     | Standby **off** (`-Standby -Off`, then start Handy). Dictate one sentence first, so that the model is loaded. Then stay silent. | None. The other cases are compared with it.                                                                        |
| `silence`      | Standby on, in a quiet room.                                                                                                    | Handy CPU: average <= 1% of the whole machine, p95 <= 2%. Working set at most 50 MB above `baseline`.              |
| `podcast`      | Standby on, with a podcast at normal volume from the laptop speakers.                                                           | Handy CPU: average <= 4%, and no 60 s above 10%. At most 20 transcriptions a minute. 0 session starts, 0 commands. |
| `intermittent` | Standby on. Say one normal sentence every 30 s, and "Jarvis, scroll down" every 2 minutes.                                      | Handy CPU: average <= 2%. Every "Jarvis, scroll down" works.                                                       |

The note has three more thresholds:

| What         | Threshold (note 8.3)                                                                                                           |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------ |
| RAM          | Handy's working set <= 1.2 GB, with the model loaded.                                                                          |
| Battery      | Standby costs at most 1.5 percentage points an hour more than standby off. The steps are in note 8.2 (two runs of 60 minutes). |
| Wake latency | From the end of "Hey Jarvis" to the start beep: at most 1.5 s in 9 of 10 tries.                                                |

- **CPU and memory** are in the summary that the script prints: "CPU, whole machine" and "Working set".
- **The 60 s limit** needs the CSV file: no 12 rows in a row with an average above 10 in `cpu_percent_machine`.
- **Transcriptions, wakes and commands** are in the `standby stats` line that Handy logs about every 10 minutes while
  standby listens: `transcribed`, `wakes`, `commands` and `rate_limited`. `transcribed` must be 200 or less per line.

## What to paste back

1. The Result columns above. For a failure, also write down what you saw and heard.
2. The four summaries that the cost script printed.
3. For a failure, the console lines that start with `standby` or `jarvis` around that time. Standby lines contain only
   codes and numbers. Lines from a session can contain what you dictated, so read them before you paste them.

## Results

Date: \_\_\_\_\_\_\_\_\_\_ Build (dev or release): \_\_\_\_\_\_\_\_\_\_ Fork commit: \_\_\_\_\_\_\_\_\_\_

| Part                               | Pass / Fail | Notes |
| ---------------------------------- | ----------- | ----- |
| 1. Indicators (1-3)                |             |       |
| 2. Sessions by voice (4-9)         |             |       |
| 3. Commands in standby (10-19)     |             |       |
| 4. Arm beep retest (20)            |             |       |
| 5. Dictation and settings (21-24)  |             |       |
| 6. False triggers (25-30)          |             |       |
| 7. Automatic pauses (31-41)        |             |       |
| 8. Jarvis off, standby off (42-44) |             |       |

| Case           | CPU avg % | CPU p95 % | Working set avg MB | Transcribed / wakes / commands | Within the threshold? |
| -------------- | --------- | --------- | ------------------ | ------------------------------ | --------------------- |
| `baseline`     |           |           |                    | -                              | -                     |
| `silence`      |           |           |                    |                                |                       |
| `podcast`      |           |           |                    |                                |                       |
| `intermittent` |           |           |                    |                                |                       |
| Battery        | -         | -         | -                  | -                              |                       |
| Wake latency   | -         | -         | -                  | -                              |                       |
