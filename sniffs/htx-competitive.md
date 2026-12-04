# G-Wolves HTXU (33e4:5617) competitive mode
Captured 2026-12-05 from https://www.mouse.fit/ (toggled off/on twice). Feature report 0, 64 bytes; offsets exclude the report id.
- write: `00 00 02 02 01 13 01 <00 off | 01 on>`
- read:  `00 00 02 02 01 93 01` -> `a1 00 02 02 01 93 01 <value>` (`a0` = not ready, read again)
