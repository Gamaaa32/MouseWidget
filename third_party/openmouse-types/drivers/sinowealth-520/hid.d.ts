import type { MouseStatus } from "../mouse-types.ts";
/**
 * The SinoWealth 520-byte report-9 family behind `258a:0136` (cable) and
 * `258a:0138` (2.4 GHz receiver): the AULA SC380 Pro and the LEOBOG GM3 share
 * both USB ids, the `0xFF02:0x02` collection and the frame format. Only the
 * model signature tells them apart, so this client reads it before anything
 * else and hands every call to that model's client. A mouse it does not know
 * is refused before a single setting is read or written.
 */
export declare class Sinowealth520HidClient {
    readonly device: HIDDevice;
    private inner;
    private naming;
    constructor(device: HIDDevice);
    static isSupported(device: HIDDevice): boolean;
    /** The connected model's refresh interval; 0 until the mouse is named. */
    get pollIntervalMs(): number;
    getDpiOptions(): number[];
    open(): Promise<void>;
    close(): Promise<void>;
    readStatus(): Promise<MouseStatus>;
    private name;
    private identify;
}
//# sourceMappingURL=hid.d.ts.map