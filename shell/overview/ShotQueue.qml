pragma Singleton
import QtQuick
import Quickshell

// Whose turn it is to take a picture of its window (WindowShot): a few at a time, so opening the
// overview on thirty windows neither stalls Hyprland nor holds thirty full-size frames at once.
Singleton {
    id: root

    readonly property int most: 3
    property var waiting: []
    property var taking: []

    function ask(shot) {
        if (root.waiting.indexOf(shot) < 0 && root.taking.indexOf(shot) < 0)
            root.waiting.push(shot);
        root.next();
    }
    function done(shot) {
        root.waiting = root.waiting.filter(function (s) { return s !== shot; });
        root.taking = root.taking.filter(function (s) { return s !== shot; });
        root.next();
    }
    function next() {
        while (root.taking.length < root.most && root.waiting.length > 0) {
            var shot = root.waiting.shift();
            root.taking.push(shot);
            shot.take();
        }
    }
}
