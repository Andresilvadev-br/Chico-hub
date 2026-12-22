export function powerPolicy(s) {
    const p = { suspend: false, pauseDecorative: false, maxFidelity: 4, decorativeHz: null, reasons: [] };
    if (s.visible === false) {
        p.suspend = true;
        p.pauseDecorative = true;
        p.reasons.push("not visible");
    }
    const lowBattery = s.batteryLevel !== undefined && s.charging === false && s.batteryLevel < 0.2;
    if (s.saveData === true || lowBattery) {
        p.maxFidelity = 2;
        p.decorativeHz = 30;
        p.reasons.push(lowBattery ? "low battery" : "data saver");
    }
    if (s.pressure === "serious") {
        p.maxFidelity = Math.min(p.maxFidelity, 1);
        p.decorativeHz = 30;
        p.reasons.push("serious compute pressure");
    }
    else if (s.pressure === "critical") {
        p.maxFidelity = 0;
        p.pauseDecorative = true;
        p.reasons.push("critical compute pressure");
    }
    return p;
}
/** Observes the signals the current platform actually provides. */
export class PowerMonitor {
    signals = {};
    listeners = new Set();
    cleanups = [];
    start() {
        if (typeof document !== "undefined") {
            const vis = () => this.update({ visible: document.visibilityState !== "hidden" });
            document.addEventListener("visibilitychange", vis);
            this.cleanups.push(() => document.removeEventListener("visibilitychange", vis));
            vis();
        }
        const nav = (typeof navigator !== "undefined" ? navigator : undefined);
        if (nav?.connection && typeof nav.connection.saveData === "boolean")
            this.update({ saveData: nav.connection.saveData });
        if (nav?.getBattery) {
            nav
                .getBattery()
                .then((b) => {
                const upd = () => this.update({ batteryLevel: b.level, charging: b.charging });
                b.addEventListener("levelchange", upd);
                b.addEventListener("chargingchange", upd);
                this.cleanups.push(() => {
                    b.removeEventListener("levelchange", upd);
                    b.removeEventListener("chargingchange", upd);
                });
                upd();
            })
                .catch(() => undefined);
        }
        const PO = globalThis.PressureObserver;
        if (PO) {
            try {
                const obs = new PO((records) => {
                    const last = records[records.length - 1];
                    if (last)
                        this.update({ pressure: last.state });
                });
                obs.observe("cpu").catch(() => undefined);
                this.cleanups.push(() => obs.disconnect());
            }
            catch {
                /* Compute Pressure API present but unusable (permissions policy) — ignore. */
            }
        }
    }
    update(partial) {
        this.signals = { ...this.signals, ...partial };
        const p = this.policy;
        for (const l of this.listeners)
            l(p);
    }
    get policy() {
        return powerPolicy(this.signals);
    }
    onChange(cb) {
        this.listeners.add(cb);
        return () => this.listeners.delete(cb);
    }
    stop() {
        for (const c of this.cleanups)
            c();
        this.cleanups = [];
        this.listeners.clear();
    }
}
