---
"@omnidotdev/terminal": patch
---

Fix new tabs re-running the command a window was launched with. Starting Omni Terminal with `-e <command>` replaced the configured shell for the whole process, so every new tab, split, and window ran that command again instead of opening a shell prompt. The command now runs once, in the first tab of the first window, and everything opened after it starts your configured shell.
