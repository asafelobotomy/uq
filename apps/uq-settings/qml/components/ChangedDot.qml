// A dot beside a page or tab with settings that aren't at their default (Highlight changed
// settings).
import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    implicitWidth: Math.round(Kirigami.Units.gridUnit * 0.4)
    implicitHeight: implicitWidth
    radius: width / 2
    /// On a row filled with the highlight colour.
    property bool onHighlight: false
    color: onHighlight ? Kirigami.Theme.highlightedTextColor : Kirigami.Theme.highlightColor
    Accessible.ignored: true
}
