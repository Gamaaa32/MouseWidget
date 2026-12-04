import { ScyroxHidClient } from "../scyrox/hid.ts";
import type { LamzuAtlantisProduct } from "@openmouse/protocol/lamzu";
/**
 * The RS3 Ultra shares CompX product ids and settings behavior with the
 * Scyrox V8S. Keep the product identity Attack Shark while reusing the
 * existing V8S control implementation. The receiver's descriptor is generic,
 * so identify the paired mouse through CompX's 0x01 handshake instead.
 */
export declare class AttackSharkCompxHidClient extends ScyroxHidClient {
    private attackSharkIdentitySettled;
    private nextAttackSharkIdentifyAt;
    private rs3UltraIdentified;
    /** The receiver can be paired with another mouse before the next open, so confirm it again. */
    close(): Promise<void>;
    protected identify(): Promise<void>;
    protected product(): LamzuAtlantisProduct | undefined;
    displayName(): string;
    static isSupported(device: HIDDevice): boolean;
}
//# sourceMappingURL=compx-hid.d.ts.map