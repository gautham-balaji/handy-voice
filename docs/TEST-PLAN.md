# Manual test plan — voice rules (first real run)

Setup: quit Handy (tray -> Quit), then in handy-upstream run `powershell -ExecutionPolicy Bypass -File voice\scripts\voice-rules.ps1 -On` and `bun tauri dev`.
Toggle: Left Ctrl + Left Shift. Speak naturally; pause briefly before command words.
SAFETY: for send tests use a WhatsApp chat with YOURSELF ("Message yourself"), never a real contact.

## Test sentences (say each as one dictation)
| # | Say | Expected paste | Enter pressed? |
|---|-----|----------------|----------------|
| 1 | "Hello world. New line. This is line two." | two lines | no |
| 2 | "Shopping list. Bullet point, milk. Bullet point, eggs. Bullet point, bread." | title + 3 "- " items | no |
| 3 | "First part. New paragraph. Second part." | blank line between | no |
| 4 | "Sounds good. Send." | "Sounds good." | YES |
| 5 | "On my way, send it." | "On my way" | YES |
| 6 | "I will send it tomorrow." | unchanged | no |
| 7 | "Send." (alone) | nothing pasted | YES |
| 8 | any plain sentence | unchanged, spacing as before | no |

## Apps (in this order)
1. Notepad (Enter adds a newline there - that is fine)
2. WhatsApp Web, message-yourself chat (Chrome and/or Edge)
3. Claude desktop, a NEW chat
4. VS Code editor tab (NOT the terminal; a pasted newline in a terminal executes the line)

## Record for each app
- Did text land? Did newline/bullets look right? Did Enter fire only on #4, #5, #7?
- Any command word mis-heard (e.g. "new line" -> "new lion")? Write the exact transcript if so.
- Feel: delay from second toggle press to text (debug build is slower than release; just note it).
- Task Manager: handy.exe / msedgewebview2 RAM while idle and right after dictating.

## Then
Turn off with `voice\scripts\voice-rules.ps1 -Off` and confirm #8 behaves exactly as stock Handy.
