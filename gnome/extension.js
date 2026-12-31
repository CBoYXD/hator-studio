// GNOME Shell bridge. All mouse access is handled by the Rust executable.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';
import Clutter from 'gi://Clutter';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';

export default class HatorStudio extends Extension {
    enable() {
        this._bin = GLib.build_filenamev([GLib.get_home_dir(), '.local', 'bin', 'hator']);
        this._button = new PanelMenu.Button(0, 'Hator Studio');
        const box = new St.BoxLayout({style: 'spacing: 5px'});
        box.add_child(new St.Icon({icon_name: 'input-mouse-symbolic', style_class: 'system-status-icon'}));
        this._label = new St.Label({text: '…', y_align: Clutter.ActorAlign.CENTER});
        box.add_child(this._label);
        this._button.add_child(box);
        this._info = this._button.menu.addAction('Pulsar 3 Pro', () => this._read());
        this._button.menu.addAction('Open Hator Studio', () => {
            try { Gio.Subprocess.new([this._bin], Gio.SubprocessFlags.NONE); }
            catch (e) { console.error(e); }
        });
        this._button.menu.connect('open-state-changed', (_menu, open) => {
            if (open) this._read();
        });
        Main.panel.addToStatusArea(this.uuid, this._button);
        this._timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 30, () => {
            this._read();
            return GLib.SOURCE_CONTINUE;
        });
        this._read();
    }

    _read() {
        if (this._proc) return;
        try {
            this._proc = Gio.Subprocess.new([this._bin, 'status', '--json'],
                Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
            this._proc.communicate_utf8_async(null, null, (proc, res) => {
                if (this._proc !== proc) return;
                this._proc = null;
                try {
                    const [, out] = proc.communicate_utf8_finish(res);
                    const q = JSON.parse(out);
                    this._label.text = (q.charging ? '⚡' : '') + q.battery + '%';
                    this._info.label.text = q.dpi + ' DPI · ' + q.rate + ' Hz · ' + q.connection;
                } catch {
                    this._label.text = '–';
                    this._info.label.text = 'Move the mouse to reconnect';
                }
            });
        } catch {
            this._proc = null;
            this._label.text = '–';
        }
    }

    disable() {
        if (this._timer) GLib.Source.remove(this._timer);
        this._timer = 0;
        this._proc = null;
        this._button?.destroy();
        this._button = this._label = this._info = null;
    }
}
