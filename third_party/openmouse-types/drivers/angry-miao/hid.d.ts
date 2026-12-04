import type { MouseLighting, MouseStatus } from "../mouse-types.ts";
import { type Am30LiftOff } from "@openmouse/protocol/angry-miao";
interface Am30DpiStage {
    x: number;
    y: number;
    rgb: number;
}
/**
 * Angry Miao Infinity .100 (AM30) on the Yichip protocol. This client owns its
 * whole stack: feature-report I/O, the receiver relay, the settings layout
 * (`@openmouse/protocol/angry-miao`), the battery, motion sync, Blast Mode and
 * both lights. Nothing is inherited from the other Yichip brands' driver.
 */
export declare class AngryMiaoHidClient {
    device: HIDDevice;
    currentProfile: number;
    private readonly transportEntry;
    /** False until `85` answers, so button mappings never go to a guessed profile. */
    private profileConfirmed;
    /** The model for the last `8F` device id, or null when it is not one we know. */
    private resolvedProfile;
    /** The relay is stateful, so exchanges run one at a time. */
    private queue;
    /** Setting changes and status reads, one whole step at a time (see `exclusive`). */
    private settingsQueue;
    /** Last Blast Mode write; on SoC firmware 1.1.1 `E2` does not reflect it. */
    private blastMode;
    /** `80` reply from the last status read. */
    private firmwareCode;
    /** Receiver version replies, kept once each answers, so a later status read retries only the missing ones. */
    private receiverFirmware;
    /** `8F` device id from the last status read; writes need a known one. */
    private deviceId;
    constructor(device: HIDDevice);
    static isSupported(device: HIDDevice): boolean;
    get transport(): "dongle" | "direct" | "bluetooth";
    private get profile();
    get supportedPollingRates(): number[];
    /** Every writable DPI step; the app validates typed stage values against it. */
    getDpiOptions(): number[];
    open(): Promise<void>;
    close(): Promise<void>;
    private enqueue;
    /**
     * Runs a whole setting change or status read before the next one starts, as the 8BitDo driver does.
     * Reads, edits and writes inside it still go through `enqueue` one report at a time. Nothing else can
     * change the device id or the profile mid-step, so a step checks them once, at its start.
     */
    private exclusive;
    private rawSend;
    private rawRead;
    /** `F7`: byte 0 = 1 when a reply is ready, byte 5 = 1 when the receiver takes a command. */
    private pollStatus;
    private waitReady;
    /** The vendor app selects the mouse and sends `FE 40` before every relayed command. */
    private prepareRelay;
    /** A reply of 64 zeros means the command was not answered; most replies echo the command id. */
    private verifyReply;
    /** Retries a relayed exchange, then sends `F6 00` so a failed relay does not leave the receiver stuck. */
    private relay;
    /** One mouse command and its reply, relayed on 2.4 GHz. */
    command(bytes: readonly number[], opts?: {
        echoes?: boolean;
    }): Promise<Uint8Array>;
    /** The body of `command`. Call it only from a task that already holds the queue. */
    private exchange;
    /** Product ids and names are shared, so only a device id we have tested may be written to. */
    private sendWrite;
    /** The body of `sendWrite`. Call it only from a task that already holds the queue. */
    private transmit;
    private assertModelVerified;
    private get modelVerified();
    /** Bluetooth replies arrive as input report 6; null from `decode` skips an unrelated report. */
    private requestBluetooth;
    private exchangeBluetooth;
    /** `77`: battery percent in byte 1. The mouse answers `88` while asleep. */
    private bluetoothBattery;
    /** `8F` bytes 1-4, LE32. */
    getDeviceId(): Promise<number>;
    getFirmwareVersion(): Promise<number>;
    getOptionParam0(): Promise<Uint8Array>;
    getReportRate(): Promise<number>;
    /** 14 slots x 4 bytes with no echo byte. Read late in a status read, so it retries once. */
    getKeyMatrix(profile?: number): Promise<Uint8Array>;
    /**
     * Read-modify-write of the whole options block; bytes not overridden are written back as read.
     * The read and the write run as one exclusive step, so another change cannot land between them.
     */
    private patchOptionParam0;
    /** The body of `patchOptionParam0`. Call it only from inside `exclusive`. */
    private patchOptions;
    private buttonSlots;
    /** Active onboard profile, 0-based, or null when `85` is not answered. */
    private readProfile;
    /** 1-based. The vendor app confirms with `85`, then always turns Blast Mode off. */
    setProfile(profile: number): Promise<number>;
    private switchProfile;
    /** `50` and `D0` name a profile, so the mappings stay read-only until `85` confirms the active one. */
    private confirmedProfile;
    getButtonOptions(): string[];
    /** The vendor app locks Left to Left Click so the mouse always keeps a primary click. */
    setButtonMapping(button: string, action: string): Promise<void>;
    private writeButton;
    /** Rewrites each button that differs from its factory action, as the vendor's restore does. */
    resetButtonMappings(): Promise<void>;
    /** All eight stage slots; stages past the count keep their values for when it grows again. */
    getDpi(): Promise<{
        stages: Am30DpiStage[];
        activeIndex: number;
        count: number;
    }>;
    /** `54`: the whole eight-stage table with the active stage and the count. */
    private writeStageTable;
    setDpiForStage(x: number, y: number, index: number): Promise<number>;
    /** Reads the table, edits one stage and writes it back; out-of-range `index` means the active stage. */
    private writeStageDpi;
    /** The stage editor's shared entry point; one value sets both axes. */
    setDpiStageValue(stage: number, dpi: number): Promise<number>;
    setDpi(dpi: number, dpiY?: number): Promise<number>;
    setDpiStageColor(index: number, color: string): Promise<string>;
    setActiveDpiStage(index: number): Promise<number>;
    /** The DPI button cycles through the first `count` stages; the active stage clamps to the last. */
    setDpiStageCount(count: number): Promise<number>;
    setReportRate(hz: number): Promise<number>;
    setPollingRate(rate: number): Promise<number>;
    setLiftOffDistance(level: Am30LiftOff): Promise<Am30LiftOff>;
    setAngleSnapping(enabled: boolean): Promise<boolean>;
    getDebounceMaxMs(): number;
    getDebounceOptions(): number[];
    /** One slider sets all three links, as in the vendor app. */
    setDebounceTime(ms: number): Promise<number>;
    getSleepOptions(): number[];
    /** The vendor app edits each link's timer on its own, so only the current link's is written. */
    setSleepTimeout(seconds: number): Promise<number>;
    private get sleepOffset();
    setRippleControl(enabled: boolean): Promise<boolean>;
    setMotionSync(enabled: boolean): Promise<boolean>;
    /** Angry Miao's "Blast Mode". */
    setTurboMode(enabled: boolean): Promise<boolean>;
    private writeBlastMode;
    private mouseLight;
    /** The vendor's mouse light panel writes its one colour into both RGB slots. */
    setLighting(lighting: Pick<MouseLighting, "mode" | "color"> & Partial<Pick<MouseLighting, "zone" | "speed" | "brightness">>): Promise<MouseLighting>;
    private writeLighting;
    /** Commands for the receiver itself: straight to it, never relayed to the mouse. */
    private receiverCommand;
    /** Raw `F7` status reply, which carries no checksum and no echo byte. */
    private readReceiverStatus;
    /** The vendor app's order: USB, a 500 ms pause, RF, LED. */
    private readReceiverFirmware;
    /** The receiver answers on its own while the mouse sleeps, is off, or is on another link. */
    private receiverOnlyStatus;
    private readReceiverLight;
    private setReceiverLight;
    readStatus(): Promise<MouseStatus>;
    private readStatusNow;
}
export {};
//# sourceMappingURL=hid.d.ts.map