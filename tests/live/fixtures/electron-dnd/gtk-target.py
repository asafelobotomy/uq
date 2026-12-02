# A GTK 4 drop target for scripts/electron-dnd-live.sh: prints "GTKDROP <what>" for each drop.
import sys
import gi
gi.require_version("Gtk", "4.0")
gi.require_version("Gdk", "4.0")
from gi.repository import Gdk, Gtk  # noqa: E402


def on_drop(_t, value, _x, _y):
    if isinstance(value, Gdk.FileList):
        print("GTKDROP files " + " ".join(f.get_path() or f.get_uri() for f in value.get_files()), flush=True)
    else:
        print("GTKDROP text " + str(value).strip(), flush=True)
    return True


def on_enter(t, _x, _y):
    drop = t.get_current_drop()
    print("GTKDROP formats " + (drop.get_formats().to_string() if drop else "?"), flush=True)
    return Gdk.DragAction.COPY


def activate(app):
    win = Gtk.ApplicationWindow(application=app, title="dnd-gtk")
    win.set_default_size(600, 500)
    label = Gtk.Label(label="drop here")
    target = Gtk.DropTarget.new(Gdk.FileList, Gdk.DragAction.COPY)
    target.set_gtypes([Gdk.FileList, str])
    target.connect("drop", on_drop)
    target.connect("enter", on_enter)
    label.add_controller(target)
    win.set_child(label)
    win.present()
    print("GTKDROP ready", flush=True)


app = Gtk.Application(application_id="uq.test.dndgtk")
app.connect("activate", activate)
sys.exit(app.run([]))
