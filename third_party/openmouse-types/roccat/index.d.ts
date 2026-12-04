/**
 * ROCCAT Kone Pro Air (`1e7d:2c8e` via the Stellar Wireless dongle, `1e7d:2c92`
 * wired) and sibling Kone Pro firmware — the read side.
 *
 * Transport: the mouse speaks on the composite's vendor interface (usage page
 * 0xFF00, usage 0x0001 — interface 2 of the dongle, interface 1 wired) with
 * plain unnumbered output reports. WebHID callers send
 * `sendReport(0, payload64)`; the mouse answers on the same interface's
 * interrupt-IN stream. There is no feature report here — a full 0x00–0xFF
 * GET sweep on this unit answered nothing (2026-10-14, Windows node-hid,
 * `captures/roccat-kone-pro-air/`).
 *
 * Payload frame layout (device coordinates, ahead of no report id):
 *
 * - `0x10 0x50 <sub>` — performance class: the settings query (0x14) and the
 *   `0x18` apply tail the vendor software sends after a write;
 * - `0x90 0x0a` — the unnamed status probe, answered `0x90 0x0a 04 00 00 — `
 *   with a body whose meaning is unresolved (see the note by
 *   `roccatIsStatusReply`).
 *
 * **This module decodes, it does not encode settings writes.** No setter ships
 * until a capture shows one landing: the 2026-10-16 session sent the vendor's
 * own settings frame by hand, got the expected echo, and the reply pages still
 * read the previously stored stage table, while a passive listener saw the
 * vendor software's reads and no write on any of the four interfaces. Frames
 * being accepted is not the same as frames being applied, and a whole-block
 * write that is not applied still costs the user their settings. The protocol
 * bytes below are kept because they are what the captures establish; the
 * encoders are not, because nothing establishes them.
 */
export declare const ROCCAT_VENDOR_ID = 7805;
export declare const ROCCAT_KONE_PRO_AIR_WIRELESS_PID = 11406;
export declare const ROCCAT_KONE_PRO_AIR_WIRED_PID = 11410;
export declare const ROCCAT_KONE_PRO_PID = 11407;
export declare const ROCCAT_PRODUCT_NAMES: ReadonlyMap<number, string>;
export declare const ROCCAT_PRODUCT_IDS: readonly number[];
/** Vendor collection on the dongle's interface 2 (interface 1 when wired). */
export declare const ROCCAT_CONFIG_USAGE_PAGE = 65280;
export declare const ROCCAT_CONFIG_USAGE = 1;
/** Payload size of every config frame; unnumbered report id 0. */
export declare const ROCCAT_PACKET_LENGTH = 64;
export declare const ROCCAT_REPORT_ID = 0;
/** Byte 0 of a 64-byte config frame: carries no discovered meaning. */
export declare const ROCCAT_FRAME_PREFIX = 16;
export declare const ROCCAT_PERFORMANCE_CLASS = 80;
export declare const ROCCAT_STATUS_COMMAND_ID = 144;
/**
 * Sub-commands of the performance class. `settingsGroup` is the settings
 * query this module sends; `applyGroup` is the `10 50 18 04` tail the vendor
 * software sends after a settings write, and appears here only because the
 * decoder has to recognise an echo of it.
 */
export declare const ROCCAT_PERFORMANCE_COMMAND: {
    readonly settingsGroup: 20;
    readonly applyGroup: 24;
};
/** Unnamed status probe SignalRGB ends its setup with: `90 0a`. */
export declare const ROCCAT_STATUS_COMMAND: readonly number[];
export declare const ROCCAT_POLLING_TABLE: readonly [125, 250, 500, 1000];
/** Opposite of the Burst Core polling dict (125 -> 0x03 here). */
export declare const ROCCAT_HZ_TO_POLLING_CODE: ReadonlyMap<number, number>;
/**
 * DPI is stored per 50 in a single byte slot, so the encodable ceiling is
 * 255 x 50 = 12,750. The vendor software advertises higher numbers, but that
 * encoding was never captured and does not fit this byte, so it is not
 * claimed here.
 */
export declare const ROCCAT_DPI_MIN = 50;
export declare const ROCCAT_DPI_MAX = 12750;
export declare const ROCCAT_DPI_STEP = 50;
/** The stored table carries five stages of each axis. */
export declare const ROCCAT_DPI_STAGE_COUNT = 5;
/** LOD byte in the settings block: 0x06 = low, 0x07 = high. */
export declare const ROCCAT_LOD: {
    readonly low: 6;
    readonly high: 7;
};
export interface RoccatDpiStages {
    /** The five 50-step slots of one axis. */
    stages: readonly number[];
    /** The counterpart five slots carried in the neighbouring byte list. */
    stagesY: readonly number[];
}
/** The empty settings query — a 0x14 frame with no arguments. */
export declare function roccatEncodeSettingsQuery(): Uint8Array<ArrayBuffer>;
/**
 * Reply to a settings query, on this unit:
 * `10 50 03 00 <word hi> <word lo> <seq> 00 <dpi table 8..17> …`. The class
 * byte 2 was 0x03 on every observed variant; frames that echo the driven
 * command (`0x14` writes) carry it at byte 2 as well. Only the frame prefix
 * and the DPI table are decoded — the remaining bytes (the device word, the
 * sequence marker, LOD/angle positions in the echo) are not established.
 */
export interface RoccatSettingsReply {
    dpi: RoccatDpiStages;
}
/** Decodes a settings echo into its DPI table, or null when the reply is not a settings frame or carries an empty (asleep) body. */
export declare function roccatDecodeSettingsReply(reply: Uint8Array): RoccatSettingsReply | null;
/** The status probe, answered `90 0a …` on the input stream. */
export declare function roccatEncodeStatus(): Uint8Array<ArrayBuffer>;
/** Reply to the status probe recorded on this unit: `90 0a 04 00 00 <byte5 — `. */
export declare function roccatIsStatusReply(reply: Uint8Array): boolean;
//# sourceMappingURL=index.d.ts.map