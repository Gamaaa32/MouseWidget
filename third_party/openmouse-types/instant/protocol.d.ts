/**
 * Instant Microelectronics A825 configuration protocol.
 *
 * Reverse-engineered from the vendor control app shipped for the Sades Kaze
 * (Instant A825), `SadesKaze(A825).[20241009].exe` → `DevDock.exe`
 * (product "New825Tab", VID 0x30FA, PIDs 0x1440/0x1E01), and verified against a
 * Sades Kaze on VID 0x30FA / PID 0x1440.
 *
 * Transport
 * ---------
 * The control collection is usage page 0xFF01, usage 1, on interface 1. Its
 * only feature report is report ID 7. The vendor app and the device both use
 * 8-byte feature reports:
 *
 *   [0x07, command, a, b, c, d, e, f]
 *
 * The same report also carries a 32-byte status block that the device returns
 * from a feature read; only the first eight bytes are used for command replies.
 *
 * Block access (command 0x18)
 * ---------------------------
 * The device exposes a 16-bit, little-endian addressed configuration memory.
 * A block is written as one frame per byte, then finished and committed:
 *
 *   07 18 03 <index> <addrLo> <addrHi> <data> <length-1>
 *   07 18 09 00      <addrLo> <addrHi> 00     <length-1>
 *   07 18 00 00      <addrLo> <addrHi> 00     00
 *
 * A byte is read by issuing the same address/length setup and then one frame
 * per byte:
 *
 *   07 18 03 00 <addrLo> <addrHi> 00 <length-1>
 *   07 18 00 00 <addrLo> <addrHi> 00 00
 *   07 18 05 <index> <addrLo> <addrHi> 00 <length-1>   → reply byte 1
 *   07 18 00 00 <addrLo> <addrHi> 00 00
 *
 * Verified on hardware: writing the byte at 0x3A and reading it back returns
 * the written value (0x0B → 0x0A → 0x0B). That byte is a lighting field, not
 * the polling rate. The 0x0000-0x0FFF image is readable with
 * `instantBlockReadFrames`.
 *
 * Direct commands
 * ---------------
 * The vendor app also writes a DPI value and a button map directly:
 *
 *   07 12 <value/8> 00 00 00 00 00        (mode 0)
 *   07 12 <value/16 high> <value/16 low> ... (other modes)
 *   07 11 00 ...                          commit
 *   07 09 ...                             button map
 *   07 17 <lo> <hi> ...                   16-bit key/function code
 *   07 13 ...                             lighting/mode
 *
 * The vendor app's Apply writes the stored image (0x0000-0x02FF plus the
 * 0x0F80 trailer). The direct commands above are read from the vendor code;
 * sending 0x12 on the tested unit changed neither the stored image nor the
 * status block.
 */
export declare const INSTANT_VENDOR_ID = 12538;
/** PIDs seen on A825 controls. 0x7F7F comes from public GM320 research. */
export declare const INSTANT_PRODUCT_IDS: ReadonlySet<number>;
export declare const INSTANT_USAGE_PAGE = 65281;
export declare const INSTANT_USAGE = 1;
export declare const INSTANT_INTERFACE = 1;
export declare const INSTANT_REPORT_ID = 7;
export declare const INSTANT_FRAME_LENGTH = 8;
/** Status block returned by a feature read on report 7. */
export declare const INSTANT_STATUS_LENGTH = 32;
export declare const INSTANT_COMMAND: {
    readonly block: 24;
    readonly dpi: 18;
    readonly apply: 17;
    readonly buttonMap: 9;
    readonly keyCode: 23;
    readonly notice: 19;
};
export declare const INSTANT_BLOCK: {
    readonly write: 3;
    readonly read: 5;
    readonly finish: 9;
    readonly commit: 0;
    readonly mode: 16;
};
/**
 * Configuration image addresses written by the vendor app's
 * `A825_WriteLightingConfig` (0x480B00). Every write is a named block; bytes
 * between blocks are untouched.
 */
export declare const INSTANT_CONFIG: {
    readonly header: 0;
    readonly keymap: 7;
    readonly stageEnable: 28;
    readonly stageColorsA: 32;
    readonly stageColorsB: 40;
    readonly sensor: 48;
    readonly lightingDirection: 58;
    readonly lighting: 62;
    readonly trailer: 3968;
};
/** Readable configuration window; the vendor app writes 0x0000-0x02FF. */
export declare const INSTANT_CONFIG_LENGTH = 4096;
/**
 * DPI gears from the vendor's `DeviceFeature.ini` `[Chip]` table. The array
 * index + 1 is the on-wire gear index (the value the vendor app stores in a
 * DPI stage); the second number in the INI is a separate firmware code.
 */
export declare const INSTANT_DPI_GEARS: readonly number[];
export declare const INSTANT_POLLING_RATES: readonly number[];
export declare function instantDpiGearIndex(dpi: number): number | null;
/** Build one 8-byte report. `params` fills bytes 2..7. */
export declare function instantFrame(command: number, params?: readonly number[]): Uint8Array;
/** Frames that write `data` to `address`, followed by finish and commit. */
export declare function instantBlockWriteFrames(address: number, data: readonly number[]): Uint8Array[];
/** Frames that prepare and read `length` bytes from `address`. */
export declare function instantBlockReadFrames(address: number, length: number): Uint8Array[];
/** Frame that requests byte `index` of the prepared read block. */
export declare function instantBlockReadByteFrame(address: number, index: number, length: number): Uint8Array;
/** The value returned by a read byte frame lives at report byte 1. */
export declare function decodeInstantReadByte(report: Uint8Array): number | null;
/** Frames that set a live DPI value and commit it. */
export declare function instantDpiFrames(dpi: number, mode?: number): Uint8Array[];
/** Enter or leave the block-write mode used at the end of an Apply. */
export declare function instantModeFrames(enter: boolean): Uint8Array[];
export interface InstantConfigImage {
    /** Bytes read from the configuration image; the array length is the requested range. */
    bytes: Uint8Array;
    /**
     * Byte at 0x3A. Ghidra shows it packs the lighting direction, symmetry and
     * a stage count (`FUN_00480b00` reads light_direction/light_symmetry here);
     * it is NOT the polling rate. Kept raw until the layout is fully named.
     */
    lightingDirectionByte: number | null;
}
export declare function decodeInstantConfig(bytes: Uint8Array): InstantConfigImage;
export interface InstantStatus {
    /** Firmware/build word at bytes 2-3, little-endian (0x0954 on the Kaze). */
    firmware: number;
    /** State byte 1; changes with device activity. */
    state: number;
    /** Sensor value at bytes 11-12, little-endian; near the active DPI. */
    sensorCpi: number;
    /** Bytes 17-19 are the fixed 0x24 0x5A 0xA5 marker. */
    magicOk: boolean;
}
export declare function decodeInstantStatus(report: Uint8Array): InstantStatus | null;
//# sourceMappingURL=protocol.d.ts.map