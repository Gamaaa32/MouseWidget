# G-Wolves HTX Ultra 8K + WLmouse Beast G — battery protocol (captured 2026-12-02)

Both receivers speak the same protocol (same chip family). Captured with tools/hid-sniffer.js
on https://www.mouse.fit/#/ (G-Wolves) and https://gm.wlmouse.gg/#/project/items (WLmouse).

| Mouse | VID:PID | Collection | Page showed |
|---|---|---|---|
| G-Wolves HTX Ultra 8K Receiver-N | 33e4:5617 | usage page 0xffff / usage 0x0000 (interface 2), feature report id 0 | 70%, not charging |
| WLMOUSE BEAST G 8K RECEIVER | 36a7:a860 | usage page 0xffff / usage 0x0000, feature report id 0 | 100% |

All traffic is 64-byte feature reports, report id 0 (hex below trimmed of trailing 00s).
Pattern: send FEAT>, wait ~100 ms, then receiveFeatureReport.

Battery (web driver polls every ~1.8 s):
```
FEAT> 00 00 02 02 00 83
FEAT< a1 00 02 02 00 83 00 48      byte 7 = battery % (0x48=72, 0x47=71, 0x46=70 as page went 72→70)
FEAT< a1 00 02 02 00 83 00 64      WLmouse: 0x64 = 100
```
byte 0 = a1 (ok; a2 seen on another command), byte 2 = target (00/01 receiver?, 02 = mouse), byte 5 = command.

Other commands seen (meaning guessed, not needed for battery):
```
00 00 02 10 00 81  -> a1 00 02 06 00 81 00 00 09 04 56 08      versions
00 00 02 01 00 85  -> a1 00 02 01 00 85 01                     WLmouse: maybe connection / power state
00 00 02 02 00 82  -> ... 4a 41 31 42 47 59 53 ...              serial-ish ASCII
```

Charging (cable plugged in) — byte 6 = 01:
```
FEAT< a1 00 02 02 00 83 01 4c      charging, 76% (reading jumps up ~8% when the cable goes in)
```
With the cable in, each mouse re-enumerates as its own USB device and the dongle disappears:
- G-Wolves -> 33e4:5608 "HTX Ultra 8K Wireless Mouse-N", same collection, same command works.
- WLmouse  -> 36a7:a861 "WLMOUSE BEAST G". Its vendor interface answers everything with
  `a0 00 02 10 00 81` (error), the official web driver can't connect either, and the cursor
  froze until the mouse was power-cycled and used on the dongle again. So a861 is deliberately
  NOT in the config: never poll the Beast G over its cable.

Mouse switched off, dongle plugged in — byte 0 = a0, no battery byte:
```
FEAT< a0 00 02 02 00 83
```
config: `"offline": [ { "offset": 0, "value": "0xa0" } ]` -> shown as asleep. Sometimes the
G-Wolves dongle doesn't answer at all instead; the timeout also maps to asleep.
