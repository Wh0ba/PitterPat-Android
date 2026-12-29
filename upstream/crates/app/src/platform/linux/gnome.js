import Gio from "gi://Gio";
import GLib from "gi://GLib";

const NAME = "io.github.rephlexzero.Pitterpat";

export default class Pitterpat {
  enable() {
    this._last = "";
    this._owner = Gio.bus_watch_name(
      Gio.BusType.SESSION, NAME, Gio.BusNameWatcherFlags.NONE,
      () => this._start(), () => this._stop());
  }

  _tell(what, words) {
    Gio.DBus.session.call(NAME, "/Pointer", NAME, what,
      new GLib.Variant("(s)", [words]), null, Gio.DBusCallFlags.NO_AUTO_START, -1, null, null);
  }

  _look() {
    const display = global.display;
    const middles = [];
    for (let i = 0; i < display.get_n_monitors(); i++) {
      if (display.get_monitor_in_fullscreen(i)) {
        const r = display.get_monitor_geometry(i);
        middles.push(`${r.x + r.width / 2},${r.y + r.height / 2}`);
      }
    }
    this._tell("Covered", middles.join(";"));
  }

  _start() {
    this._stop();
    this._full = global.display.connect("in-fullscreen-changed", () => this._look());
    this._look();
    this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 16, () => {
      const [x, y, mods] = global.get_pointer();
      const pressed = mods & 256 ? 1 : 0;
      const now = `${x},${y},${pressed},${global.stage.width},${global.stage.height}`;
      if (now !== this._last) {
        this._last = now;
        this._tell("Moved", now);
      }
      return GLib.SOURCE_CONTINUE;
    });
  }

  _stop() {
    if (this._timer)
      GLib.source_remove(this._timer);
    if (this._full)
      global.display.disconnect(this._full);
    this._timer = 0;
    this._full = 0;
    this._last = "";
  }

  disable() {
    this._stop();
    Gio.bus_unwatch_name(this._owner);
  }
}
