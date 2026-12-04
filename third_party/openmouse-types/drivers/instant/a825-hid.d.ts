import type { MouseStatus } from "../mouse-types.ts";
import { type InstantConfigImage } from "@openmouse/protocol/instant";
/**
 * Sades Kaze / Instant A825 control client.
 *
 * Reads the 32-byte status block and the stored configuration image. Settings
 * framing is implemented in `@openmouse/protocol/instant`. The DPI command has
 * no observable read-back on this firmware and the polling-rate field is not yet
 * mapped, so the panel shows this device as read-only.
 */
export declare class InstantA825HidClient {
    readonly device: HIDDevice;
    private config;
    private status;
    private queue;
    private generation;
    private opening;
    private closing;
    constructor(device: HIDDevice);
    static isSupported(device: HIDDevice): boolean;
    getDpiOptions(): number[];
    getPollingRateOptions(): number[];
    open(): Promise<void>;
    close(): Promise<void>;
    /** Raw 32-byte status report, including report ID 7. */
    getRawStatusReport(): Uint8Array | null;
    /** Cached 0x0000-0x02FF configuration image, or null before it is read. */
    getConfigImage(): InstantConfigImage | null;
    private serialize;
    private send;
    private readStatusReport;
    /** Read one byte from the configuration image, using the vendor read path. */
    private readByte;
    /**
     * Read the stored configuration image. A full read is 0x1000 one-byte
     * transfers; read a small range when only a few bytes matter.
     */
    readConfigImage(length?: number): Promise<InstantConfigImage>;
    readStatus(): Promise<MouseStatus>;
    /**
     * Send the vendor's live DPI command. Kept for protocol tooling; the panel
     * does not expose it because this firmware gives no read-back for the value.
     */
    setLiveDpi(dpi: number, mode?: number): Promise<number>;
}
//# sourceMappingURL=a825-hid.d.ts.map