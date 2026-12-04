import type { MouseStatus } from "../mouse-types.ts";
import { type RoccatSettingsReply } from "../../roccat/index.ts";
/**
 * ROCCAT Kone Pro Air and Kone Pro over their vendor 0xFF00:0x0001 output
 * channel (see `@openmouse/protocol/roccat`). Frames are 64-byte unnumbered
 * output reports; the mouse answers on the same interface's input stream,
 * echoing the frame's class byte 1.
 *
 * **Read-only.** The driver reads the stored DPI stage table and reports what
 * it could verify; it ships no setter. The reason is on the wire, not in the
 * code: on 2026-10-16 the vendor's own settings frame was sent by hand, the
 * mouse echoed it, and its reply pages still read the previously stored stage
 * table, while a passive listener saw the vendor software polling and no
 * settings write on any of the four interfaces. A user-mode write to this unit
 * is acknowledged without being applied, and a whole-block write that is not
 * applied still costs the user their settings, so the write path stays out
 * until a capture shows one landing. `docs/roccat-kone-pro-air-testing.md`
 * records the session.
 *
 * What is verified on hardware (see `captures/roccat-kone-pro-air/`): the
 * settings query answers with a full stage table once the mouse is awake, the
 * status stream answers `90 0a 04 …`, and an asleep mouse echoes an empty body
 * that the decoder treats as no data rather than as five stages of 0 DPI.
 */
export declare class RoccatHidClient {
    readonly device: HIDDevice;
    private queue;
    /** Wraps a device the registry has already matched. */
    constructor(device: HIDDevice);
    /** Matches a Kone Pro (Air) that exposes the 0xFF00:0x0001 vendor collection. */
    static isSupported(device: HIDDevice): boolean;
    /** No discrete list: the five-stage table drives the DPI card instead. */
    getDpiOptions(): number[];
    /** Opens the device if the vendor link is still closed. */
    open(): Promise<void>;
    /** Closes the vendor link. */
    close(): Promise<void>;
    /** Product label for the UI. */
    displayName(): string;
    /** Brand tag reported in MouseStatus. */
    deviceBrand(): MouseStatus["brand"];
    /** Wireless on the dongle pid, wired otherwise. */
    connectionType(): "Wired" | "Wireless";
    /** The four rates the polling byte can encode, for the read-only report. */
    getSupportedPollingRates(): number[];
    /** Serializes device work so transactions cannot interleave. */
    private run;
    /** Sleeps for the echo window. */
    private delay;
    /**
     * Sends one unnumbered 64-byte output report on the vendor interface. All
     * writes here are queries; callers serialize.
     */
    private write;
    /**
     * Sends a frame and collects the echo the mouse answers with on the input
     * stream. The echo matches on frame byte 1 (the report's class byte), the
     * one byte every captured variant echoes verbatim.
     */
    private transact;
    /**
     * The DPI table read. Null when the mouse never answers the query, or when it
     * answers with the empty body an asleep mouse sends.
     */
    readDpiTable(): Promise<RoccatSettingsReply | null>;
    /** Sends the settings query and decodes the echo, without queueing. */
    private readTable;
    /**
     * Status snapshot. The stored DPI table is the only field read from the
     * mouse. Which stage the mouse is currently using is not in the reply, so
     * the current DPI, the active stage, the polling rate, LOD, angle snapping,
     * debounce and battery all stay unknown: the echo carries no established
     * position for the first six, and the status byte's meaning is unresolved
     * for the last.
     */
    readStatus(): Promise<MouseStatus>;
}
//# sourceMappingURL=hid.d.ts.map