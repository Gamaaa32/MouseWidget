import type { MouseLighting, MouseStatus } from "../mouse-types.ts";
import { type RedragonM719ProDpiLedMode } from "@openmouse/protocol/redragon";
/**
 * WebHID driver client for the Redragon M719RGB-PRO (INVADER PRO) gaming mouse
 * (`0x25a7:0xfa7e` 2.4 GHz wireless receiver and `0x25a7:0xfab0` wired USB).
 * Also drives the Redragon M991 (`0x25a7:0xfa07` receiver, `0x25a7:0xfa08`
 * wired), which runs the same CompX firmware protocol with a PAW3370 sensor
 * and a ninth button; the model follows the PID.
 */
export declare class RedragonM719ProHidClient {
    readonly device: HIDDevice;
    private readonly model;
    private cmdDevice;
    private notifyDevice;
    private ambiguousPeers;
    private channelsResolved;
    private handshakeCompleted;
    private queue;
    private notificationListener;
    private lastRgbSpeed;
    private lastRgbBrightness;
    private lastRgbColor;
    private waiter;
    private readonly onInputReport;
    /**
     * Create a new Redragon M719RGB-PRO WebHID client bound to `device`.
     */
    constructor(device: HIDDevice);
    /**
     * Return `true` when `device` is a Redragon M719RGB-PRO command or response HID collection.
     */
    static isSupported(device: HIDDevice): boolean;
    /**
     * Score how suitable `device` is as the primary handle for a Redragon M719RGB-PRO,
     * preferring combined or command (`0xff02`) collections over notify-only (`0xff01`) siblings.
     */
    static supportScore(device: HIDDevice): number;
    /**
     * Return the human-readable model name (`"Redragon M719RGB-PRO"`).
     */
    displayName(): string;
    /**
     * Return the canonical brand identifier (`"Redragon"`).
     */
    deviceBrand(): "Redragon";
    /**
     * Return `true` when connected via the 2.4 GHz wireless receiver.
     */
    isWireless(): boolean;
    /**
     * Return all discrete DPI steps supported by the PAW3325 hardware lookup table.
     */
    getDpiOptions(): number[];
    /**
     * Return the supported USB polling rates in Hz (`[125, 250, 500, 1000]`).
     */
    getSupportedPollingRates(): number[];
    /**
     * Bind command (`0xff02`, Feature Report 8) and response (`0xff01`, Input Report 9)
     * collections whether the platform exposes them on one `HIDDevice` or across
     * sibling `HIDDevice` entries in `navigator.hid.getDevices()`.
     * Marks the pairing ambiguous if multiple distinct split devices match the missing channel.
     */
    bindPeers(devices: readonly HIDDevice[]): void;
    /**
     * Open the command and response HID collections and attach the input report listener.
     */
    open(): Promise<void>;
    /**
     * Abort any in-flight command waiter and close all bound HID interfaces in serialized order.
     */
    close(): Promise<void>;
    /**
     * Subscribe to asynchronous hardware notifications (physical DPI stage or profile button changes).
     */
    startNotifications(onChange?: () => void): Promise<boolean>;
    /**
     * Read the full mouse configuration, battery state, DPI stages, lighting zones, and button mappings.
     */
    readStatus(): Promise<MouseStatus>;
    /**
     * Write and verify the USB polling rate (`125`, `250`, `500`, or `1000` Hz) at EEPROM `0x0000`.
     */
    setPollingRate(hz: number): Promise<number>;
    /**
     * Update the DPI value of the currently active DPI stage.
     */
    setDpi(dpi: number): Promise<number>;
    /**
     * Update the DPI value for a specific 0-based stage index (`0..4`).
     */
    setDpiStageValue(stage: number, dpi: number): Promise<number>;
    /**
     * Switch the active 0-based DPI stage index (`0..stageCount-1`) at EEPROM `0x0004`.
     */
    setActiveDpiStage(stage: number): Promise<number>;
    /**
     * Set the number of enabled DPI stages (`1..5`) at EEPROM `0x0002`, clamping
     * `activeDpiStage` first if the active stage index would exceed `count - 1`.
     */
    setDpiStageCount(count: number): Promise<number>;
    /**
     * Set the indicator RGB colour (`#rrggbb`) for a specific 0-based DPI stage (`0..4`).
     */
    setDpiStageColor(stage: number, color: string): Promise<string>;
    /**
     * Set the DPI indicator / logo LED mode (`0` Off, `1` Steady, `2` Breathing) at EEPROM `0x004c`.
     */
    setDpiIndicatorMode(mode: RedragonM719ProDpiLedMode): Promise<RedragonM719ProDpiLedMode>;
    /**
     * Update either the main RGB zone (`"Mouse"`, EEPROM `0x00a0`) or the DPI indicator
     * LED zone (`"DPI indicator"`, EEPROM `0x004c`).
     */
    setLighting(lighting: MouseLighting): Promise<MouseLighting>;
    /**
     * Assign an action (direct click, DPI/profile control, multimedia key, or keyboard shortcut)
     * to one of the 8 physical buttons, ensuring at least one button retains `"Left click"`.
     */
    setButtonMapping(button: string, action: string): Promise<void>;
    /**
     * Build a placeholder `MouseStatus` when the wireless mouse is asleep or an EEPROM read fails.
     */
    private unreadyStatus;
    /**
     * Build the `"Mouse"` main RGB zone descriptor from a decoded 7-byte EEPROM record.
     */
    private buildMainLighting;
    /**
     * Build the `"DPI indicator"` zone descriptor using the active stage's colour.
     */
    private buildDpiIndicatorLighting;
    /**
     * Ensure the HID interfaces are open, the wireless mouse is awake, and the handshake has run.
     */
    private requireReady;
    /**
     * Query `GetConnectStatus` (`0x03`) to check whether the wireless mouse is awake.
     */
    private checkOnline;
    /**
     * Perform the `Cmd 0x01` 4-byte challenge/response handshake and `Cmd 0x02` driver-status notice once per session.
     */
    private ensureHandshake;
    /**
     * Query `GetBattery` (`0x04`) and decode the current battery percentage and charging flag.
     */
    private readBattery;
    /**
     * Read the number of active DPI stages (`1..5`) from EEPROM `0x0002`.
     */
    private readStageCount;
    /**
     * Read the 0-based active DPI stage index (`0..4`) from EEPROM `0x0004`.
     */
    private readActiveStageIndex;
    /**
     * Write a 4-byte PAW3325 DPI stage record and verify all 4 read-back bytes and checksum.
     */
    private writeStageDpi;
    /**
     * Read all 8 physical button slots from the matrix at `0x0060` and any extended
     * 32-byte combo payloads from `0x0100 + slot * 0x20`.
     */
    private readButtons;
    /**
     * Read the full EEPROM configuration snapshot (polling rate, stages, stage colours,
     * DPI indicator LED mode, button matrix, and main RGB lighting).
     */
    private readHardwareSnapshot;
    /**
     * Read `length` bytes from EEPROM starting at `address` in chunks of up to 10 bytes.
     */
    private readEeprom;
    /**
     * Write `data` to EEPROM starting at `address` in chunks of up to 10 bytes, retrying on MCU busy replies.
     */
    private writeEeprom;
    /**
     * Send a 16-byte Feature Report `0x08` command without waiting for a response report.
     */
    private sendOnly;
    /**
     * Send a 16-byte Feature Report `0x08` command and await its matching Input Report `0x09` response.
     */
    private exchange;
    /**
     * Reject and clear the current command waiter if one is active.
     */
    private failWaiter;
    /**
     * Enqueue an async operation on the client's serial execution promise chain.
     */
    private serialized;
}
//# sourceMappingURL=m719-pro-hid.d.ts.map