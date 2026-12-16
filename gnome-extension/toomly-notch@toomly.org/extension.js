import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const TARGET_TITLE = 'Toomly Notch';
const TOP_OFFSET_PX = 6;

export default class ToomlyNotchExtension extends Extension {
    enable() {
        this._tracked = new Map();
        this._createdId = global.display.connect('window-created', (_display, win) => {
            this._maybeTrack(win);
        });

        for (const actor of global.get_window_actors()) {
            this._maybeTrack(actor.meta_window);
        }
    }

    disable() {
        if (this._createdId) {
            global.display.disconnect(this._createdId);
            this._createdId = null;
        }
        for (const [win, ids] of this._tracked.entries()) {
            for (const id of ids) {
                win.disconnect(id);
            }
        }
        this._tracked.clear();
    }

    _maybeTrack(win) {
        if (!win || this._tracked.has(win)) {
            return;
        }
        const checkAndPlace = () => {
            if (win.get_title() !== TARGET_TITLE) {
                return;
            }
            this._positionTopCenter(win);
        };

        const titleId = win.connect('notify::title', checkAndPlace);
        const sizeId = win.connect('size-changed', checkAndPlace);
        this._tracked.set(win, [titleId, sizeId]);

        GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            checkAndPlace();
            return GLib.SOURCE_REMOVE;
        });
    }

    _positionTopCenter(win) {
        if (win.get_window_type() !== Meta.WindowType.NORMAL) {
            return;
        }
        win.make_above();
        win.stick();

        const monitorIdx = global.display.get_primary_monitor();
        const monitor = global.display.get_monitor_geometry(monitorIdx);
        const frame = win.get_frame_rect();
        const x = monitor.x + Math.floor((monitor.width - frame.width) / 2);
        const y = monitor.y + TOP_OFFSET_PX;
        win.move_frame(true, x, y);
    }
}
