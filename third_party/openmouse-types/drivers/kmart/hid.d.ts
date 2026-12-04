import type { MouseLighting, MouseStatus } from "../mouse-types.ts";
import { type KmartLiftOffLevel, type KmartM802MacroEvent } from "@openmouse/protocol/kmart";
/**
 * Feature-report client for XCTECH 0x248a:0x5b2e/0x5b2f gaming mice:
 * - Kmart 43499755 (model tag "M361*", sensor 0x25 PMW3325)
 * - Delux M800 Pro (model tag "M802", sensor 0x70 PAW3370/M802)
 *
 * Both models share the USB IDs, receiver product string, and 32-byte
 * report-0x0c framing, so the client reads the status reply's model tag first
 * and exposes M802-only controls (DPI stage editor, LOD, debounce, sleep) only
 * after confirming an M802 device.
 */
export declare class KmartHidClient {
    readonly device: HIDDevice;
    private queue;
    private sequence;
    private stages;
    /** The mouse cannot report its DPI table; only stages this session wrote are known. */
    private stagesWritten;
    /** True after a DPI write failed confirmation, so neither old nor new stages can be trusted. */
    private stagesUncertain;
    private detectedBrand;
    private isM802;
    private sensor;
    private lastPollingRateHz;
    private lastLiftOffDistance;
    private lastDebounceMs;
    private lastSleepTimeout;
    private dpiColors;
    private buttonMappings;
    /** Buttons confirmed to hold "Left click" on hardware during this session. */
    private verifiedLeftClickButtons;
    private lightingState;
    /** M802-only controls attached once `M802` is confirmed on the wire. */
    getDebounceOptions?: () => readonly number[];
    getSleepOptions?: () => number[];
    getButtonOptions?: () => string[];
    getButtonMappings?: () => Record<string, string>;
    getDefaultButtonMappings?: () => Record<string, string>;
    setDpiStageValue?: (stage: number, dpi: number) => Promise<number>;
    setActiveDpiStage?: (stage: number) => Promise<number>;
    setDpiStageCount?: (count: number) => Promise<number>;
    setDpiStageColor?: (stage: number, color: string) => Promise<string>;
    setLiftOffDistance?: (level: KmartLiftOffLevel) => Promise<KmartLiftOffLevel>;
    setDebounceTime?: (ms: number) => Promise<number>;
    setSleepTimeout?: (seconds: number) => Promise<number>;
    setButtonMapping?: (button: string, action: string) => Promise<string>;
    resetButtonMappings?: () => Promise<void>;
    setM802Macro?: (slot: number, events: readonly KmartM802MacroEvent[]) => Promise<void>;
    setLighting?: (lighting: Pick<MouseLighting, "mode"> & Partial<Pick<MouseLighting, "zone" | "color" | "brightness" | "speed">>) => Promise<MouseLighting>;
    constructor(device: HIDDevice);
    static isSupported(device: HIDDevice): boolean;
    deviceBrand(): "Kmart" | "Delux";
    get pollIntervalMs(): number;
    getDpiOptions(): number[];
    getSupportedPollingRates(): number[];
    open(): Promise<void>;
    close(): Promise<void>;
    startNotifications(_onChange?: () => void): Promise<boolean>;
    readStatus(): Promise<MouseStatus>;
    /** Sets the active stage's DPI, keeping the other stages the driver last wrote. */
    setDpi(dpi: number): Promise<number>;
    setPollingRate(rate: number): Promise<number>;
    private buildM802Status;
    private applyModelIdentity;
    private attachM802Controls;
    private buildM802Lighting;
    private clampedStageCount;
    private writeDpiTable;
    /** Writes were verified through the receiver only; the cable stays read-only until tested. */
    private requireVerifiedPath;
    private requireLinked;
    private queryStatus;
    private write;
    private nextSequence;
    private run;
}
//# sourceMappingURL=hid.d.ts.map