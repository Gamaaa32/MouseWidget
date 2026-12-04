# ATK F1 V3 Ultimate+, CRDRAKO KO-ONE, WLmouse Beast Max — battery protocol (captured 2026-12-02)

## ATK F1 V3 Ultimate+ — https://hub.atk.pro/
Dongle `373b:1278` "Wireless mouse 8k dongle-L" (Compx). Vendor collection usage page 0xff02 /
usage 0x0002, output + input report id 8, 16 data bytes, last byte = checksum (constant here).
The hub does NOT poll; it reads battery when the device page opens.
```
OUT 8 | 04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 49
IN  8 | 04 00 00 00 02 2d 00 0f 09 ...    byte 5 = 0x2d = 45% (page showed 45%); 0f09 = 3849 mV?
```
When the mouse is idle it falls asleep within seconds and the dongle sends NO reply at all
(both from hidlist and from the hub page) -> timeout -> shown as asleep. Moving the mouse wakes it.
Not captured: charging flag, real "mouse off" reply.

### Second ATK: X1 Air+ — identical dongle
Its dongle is ALSO `373b:1278` with the SAME serial `541505796617` (Windows gives the 2nd one a
made-up instance id). Only the USB port differs, so vid/pid/serial can't tell them apart.
Same battery command (X1 Air: `04 ... 02 64` = 100%).
Command 0x12 (sent by the hub on open) answers differently per mouse:
```
OUT 8 | 12 00 00 00 00 00 00 00 00 00 00 00 00 00 00 3b
IN  8 | 12 00 00 00 02 01 21     F1 V3 Ultimate+
IN  8 | 12 00 00 00 02 05 20     X1 Air+
```
config: `"identify"` sends 0x12 to each dongle and keeps the one whose bytes 5/6 match.
0x12 is answered by the MOUSE, not the dongle: while a mouse sleeps nothing answers, so both
show asleep until moved. Verified: F1 45%, X1 Air 100%, 3 polls in a row, each correct.
The hub also sends `01 .. 08 <4 random-looking bytes>` (handshake/auth?) — not needed for battery.

## CRDRAKO KO-ONE — https://panel.crdrako.com/#/
`373e:006a` "CRDRAKO KO-ONE", usage page 0xffff / usage 0x0000, 64-byte feature report id 0.
Same protocol family as G-Wolves / WLmouse, but the target byte is 00, not 02:
```
FEAT> 00 00 00 02 00 83
FEAT< a1 00 00 02 00 83 01 03      byte 6 = 01 charging, byte 7 = 3% (page showed 3%, charging)
```
Captured while charging on its cable (006a = the mouse's wired PID).

On the dongle `373e:006b` "CRDRAKO KO-ONE 8K RECEIVER" the panel uses target **02**:
```
FEAT> 00 00 02 02 00 83
FEAT< a1 00 02 02 00 83 00 0e      14% right after unplugging the cable; hidlist read 2% a minute later
```
(The reading is inflated while/just after charging, like G-Wolves.) The config uses the dongle only
(006b, target 02) because the generic driver sends one request per mouse; on its cable it shows
as "dongle unplugged".
Do NOT click "FW Update" / "Pair Tool" on that page.

## WLmouse Beast Max — https://gm.wlmouse.gg/#/project/items
Dongle `36a7:a880` "WLMOUSE BEAST MAX 8K RECEIVER". Identical to Beast G (see gwolves-wlmouse.md):
```
FEAT> 00 00 02 02 00 83
FEAT< a1 00 02 02 00 83 00 5e      94% (page showed BAT:94%)
```
Its wired PID (likely a881) is deliberately not configured, same as Beast G.
