// Status from @openmouse/protocol -> panel rows. A row exists only when the mouse reported the
// value and the driver has the setter for it.
//
// status field          setter                       owner's driver
// dpi                   setDpi                       all
// pollingRateHz         setPollingRate               all
// liftOffDistance       setLiftOffDistance           logitech, wlmouse, gwolves, atk
// motionSync            setMotionSync                wlmouse, atk
// angleSnapping/ripple  setAngleSnapping/RippleControl wlmouse, atk
// debounceMs            setDebounceTime              wlmouse, atk
// sleepTimeout (s)      setSleepTimeout              wlmouse, atk
// performanceMode       setPerformanceMode           atk, lamzu (CRDRAKO "competitive mode")
// analogButtonTuning    setAnalogButtonTuning(0|1, {actuation, rapidTrigger, haptics})   logitech
// magneticButtons       setMagneticTriggerPoint(0|1, n), setMagneticRapidTrigger(0|1, on, level)

// [tab, status field, label, type, setter, options]
const SIMPLE = [
  ["sensor", "dpi", "DPI", "number", "setDpi"],
  ["sensor", "pollingRateHz", "Polling rate (Hz)", "choice", "setPollingRate", (s) => s.supportedPollingRates],
  ["sensor", "liftOffDistance", "Lift-off distance", "choice", "setLiftOffDistance", (s) => s.supportedLiftOffDistances ?? ["Low", "Medium", "High"]],
  ["sensor", "motionSync", "Motion sync", "toggle", "setMotionSync"],
  ["sensor", "angleSnapping", "Angle snapping", "toggle", "setAngleSnapping"],
  ["sensor", "rippleControl", "Ripple control", "toggle", "setRippleControl"],
  ["click", "debounceMs", "Debounce (ms)", "number", "setDebounceTime"],
  ["click", "speedClickLeft", "Left speed click", "toggle", "setSpeedClickLeft"],
  ["click", "speedClickRight", "Right speed click", "toggle", "setSpeedClickRight"],
  ["more", "sleepTimeout", "Sleep after (s)", "number", "setSleepTimeout"],
  ["more", "performanceMode", "Performance mode", "toggle", "setPerformanceMode"],
  ["more", "longRangeMode", "Long range mode", "toggle", "setLongRangeMode"],
  ["more", "hyperMode", "Hyper mode", "toggle", "setHyperMode"],
  ["more", "turboMode", "Turbo mode", "toggle", "setTurboMode"],
];

export function buildTabs(status, client) {
  const tabs = { sensor: [], click: [], more: [] };
  const can = (name) => !client || typeof client[name] === "function";
  const add = (tab, row) => row.value != null && tabs[tab].push(row);

  for (const [tab, field, label, type, setter, options] of SIMPLE) {
    if (!can(setter)) continue;
    const choices = options?.(status);
    if (type === "choice" && !choices?.length) continue;
    add(tab, {
      id: field,
      label: field === "performanceMode" && ["CRDRAKO", "G-Wolves"].includes(status.brand) ? "Competitive mode" : label,
      type,
      options: choices,
      value: status[field],
      write: (c, v) => c[setter](v),
      read: (s) => s[field],
    });
  }

  const sides = ["Left", "Right"];
  const analog = status.analogButtonTuning;
  if (analog && can("setAnalogButtonTuning")) {
    analog.buttons.forEach((button, i) => {
      const field = (key, label, type, max, min = 1) =>
        add("click", {
          id: key + i,
          label: `${sides[i]} ${label}`,
          type,
          min: type === "number" ? min : undefined,
          max,
          value: button[key],
          // the feature writes all values of a button at once
          write: (c, v) => c.setAnalogButtonTuning(i, { ...button, [key]: v }),
          read: (s) => s.analogButtonTuning?.buttons[i]?.[key],
        });
      field("actuation", "actuation", "number", analog.maxActuation);
      field("rapidTriggerEnabled", "rapid trigger", "toggle");
      field("rapidTrigger", "rapid trigger level", "number", analog.maxRapidTrigger);
      field("haptics", "haptics", "number", analog.maxHaptics, 0); // package limits: others start at 1
    });
  }

  const magnetic = status.magneticButtons;
  magnetic?.buttons.forEach((button, i) => {
    const read = (key) => (s) => s.magneticButtons?.buttons[i]?.[key];
    const rt = magnetic.rapidTriggerRange;
    if (can("setMagneticTriggerPoint"))
      add("click", { id: "trigger" + i, label: `${sides[i]} actuation`, type: "number", ...magnetic.triggerPointRange,
        value: button.triggerPoint, write: (c, v) => c.setMagneticTriggerPoint(i, v), read: read("triggerPoint") });
    if (!rt || !can("setMagneticRapidTrigger")) return;
    if (magnetic.rapidTriggerSwitch)
      add("click", { id: "rtOn" + i, label: `${sides[i]} rapid trigger`, type: "toggle", value: button.rapidTriggerEnabled,
        write: (c, v) => c.setMagneticRapidTrigger(i, v, button.rapidTrigger ?? rt.min), read: read("rapidTriggerEnabled") });
    add("click", { id: "rtLevel" + i, label: `${sides[i]} rapid trigger level`, type: "number", ...rt, value: button.rapidTrigger,
      write: (c, v) => c.setMagneticRapidTrigger(i, button.rapidTriggerEnabled ?? true, v), read: read("rapidTrigger") });
  });

  return tabs;
}
