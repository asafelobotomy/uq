// One setting: a label on the left, its control(s) on the right; when the row is too narrow for
// both side by side (a small window), the controls go under the label instead. When `highlight` (bound to
// App.highlight by the page) becomes this row's `settingId`, the row scrolls into view and
// flashes for 2 s. Under the label, `source` (uqd's `{source, detail}` for the row) says where the
// live value comes from; `uq` or none shows nothing, so the row keeps its height.
// A setting that isn't at its default is marked (Highlight changed settings): a tinted row with a
// bar at its left edge, and a button after the label that says what the default is and puts it
// back. Which rows those are comes from the nearest item around the row with a `changedSettings`
// map ({settingId: what the default is}): the window for uQ's own pages, the page itself for an
// app's, so no page passes it to its rows.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "plain.js" as Plain

Rectangle {
    id: row

    property string settingId
    /// Marks a row for SettingsCard, which lays rows out two to a line in a card that spans both
    /// columns of a wide tab.
    readonly property bool isSettingRow: true
    property string label
    /// An icon before the label: what the setting is about, at a glance.
    property string iconName: ""
    /// A longer explanation, shown as a "?" tooltip after the label.
    property string help: ""
    /// The controls take the row's whole width (a gallery, a canvas, a row of tiles) instead of
    /// their own; give them `Layout.fillWidth`. Never size them from the card's width: the card's
    /// width follows its contents, and the two chase each other.
    property bool wideControls: false
    property string highlight
    readonly property bool flashing: flash.running
    /// The controls sit under the label: there is no room for them beside it.
    readonly property bool stacked: {
        if (row.width <= 0 || slot.children.length === 0)
            return false;
        const sp = Kirigami.Units.largeSpacing;
        const label = labelText.short ? labelText.fullWidth : Kirigami.Units.gridUnit * 10;
        const help = (rowHelp.visible ? rowHelp.implicitWidth + Kirigami.Units.smallSpacing : 0) + (row.marked ? putBack.implicitWidth + Kirigami.Units.smallSpacing : 0);
        const icon = rowIcon.visible ? rowIcon.implicitWidth + sp : 0;
        const controls = row.wideControls ? Kirigami.Units.gridUnit * 10 : slot.implicitWidth;
        const need = Kirigami.Units.smallSpacing * 2 + icon + (labelColumn.visible ? label + help + sp : 0) + controls;
        // A little slack: a control can grow a few pixels once its value arrives.
        return need + Kirigami.Units.largeSpacing > row.width;
    }
    default property alias content: slot.data
    /// Where the live value comes from: `{source, detail}` from the page's `sources`, or null.
    property var source: null
    /// Whether **Open user.lua** opens the file (tests turn it off).
    property bool opensFiles: true
    readonly property string sourceKind: source && source.source ? source.source : ""
    readonly property var sourceDetail: source && source.detail ? source.detail : ({})
    readonly property string sourceText: {
        switch (sourceKind) {
        case "theme":
            return "From the theme";
        case "profile":
            return sourceDetail.name ? "From the " + sourceDetail.name + " profile" : "From a profile";
        case "default":
            return "Default";
        case "user_lua":
            return sourceDetail.line ? "Overridden in user.lua, line " + sourceDetail.line : "Overridden in user.lua";
        case "runtime":
            return "Changed while running (not by uQ)";
        case "error":
            return sourceDetail.message ? String(sourceDetail.message) : "";
        default:
            return "";
        }
    }
    /// The item around the row whose `changedSettings` it follows, and the one that says whether
    /// to mark them (`markChanges`, the window); null outside a page.
    property var changesOwner: null
    property var marksOwner: null
    /// What names the row for the map (`changedKey`): an app's wrapper around it, or the row
    /// itself, where the row's
    /// `settingId` is a search target of a whole card, or empty.
    property var keyedBy: null
    readonly property string changeId: row.keyedBy ? String(row.keyedBy.changedKey) : row.settingId
    /// This setting isn't at its default (whether or not it is marked).
    readonly property bool changedHere: {
        const map = row.changesOwner ? row.changesOwner.changedSettings : null;
        return row.changeId !== "" && !!map && map[row.changeId] !== undefined;
    }
    readonly property string defaultText: row.changedHere ? String(row.changesOwner.changedSettings[row.changeId] || "") : ""
    /// The row shows its mark.
    readonly property bool marked: row.changedHere && !!row.marksOwner && row.marksOwner.markChanges === true
    readonly property bool canPutBack: row.marked && typeof row.changesOwner.resetSetting === "function"
    readonly property string changedText: "Changed from the default" + (row.defaultText !== "" ? " (" + row.defaultText + ")" : "")
    readonly property string userLuaUrl: sourceDetail.path ? "file://" + sourceDetail.path.split("/").map(encodeURIComponent).join("/") : ""

    /// **Open user.lua** was pressed; `line` is the line that sets this value.
    signal openUserLua(int line)
    /// **Re-apply** was pressed: put uQ's value back over the one changed while running.
    signal reapply()

    function flashNow() {
        flash.restart();
        revealer.reveal(row, Kirigami.Units.largeSpacing);
    }
    /// The SettingsTab this row is on, if any.
    function tabOf() {
        for (let p = row.parent; p; p = p.parent) {
            if (p.isSettingsTab === true)
                return p;
        }
        return null;
    }
    function findOwners() {
        let owner = null;
        let marks = null;
        let keyed = null;
        // The row itself first: a page's own row type can hold its `changedKey`.
        for (let p = row; p && !marks; p = p.parent) {
            if (!owner && !keyed && p.changedKey !== undefined)
                keyed = p;
            if (!owner && p.changedSettings !== undefined)
                owner = p;
            if (p.markChanges !== undefined)
                marks = p;
        }
        row.keyedBy = keyed;
        row.changesOwner = owner;
        row.marksOwner = marks;
    }
    /// The tab counts its marked rows, for the dot on its button.
    property var countedBy: null
    function countOnTab() {
        const tab = row.marked ? tabOf() : null;
        if (tab === row.countedBy)
            return;
        if (row.countedBy)
            row.countedBy.markedRows--;
        if (tab)
            tab.markedRows++;
        row.countedBy = tab;
    }
    /// A control with no name of its own is read out by the row's label: a screen reader said
    /// only "combo box" for the controls of an app's page.
    function nameControls(item, depth) {
        for (const c of item.children) {
            // A field, a number box, a drop-down or a slider; a switch or a tick without text.
            const control = c.placeholderText !== undefined || c.valueFromText !== undefined || c.currentIndex !== undefined && c.displayText !== undefined || c.visualPosition !== undefined && c.text === undefined || c.checkable === true && c.text === "";
            if (control && c.Accessible.name === "") {
                c.Accessible.name = Qt.binding(() => row.label);
                // A number box's own field takes the focus.
                if (c.valueFromText !== undefined && c.contentItem)
                    c.contentItem.Accessible.name = Qt.binding(() => row.label);
            }
            if (!control && depth > 0)
                nameControls(c, depth - 1);
        }
    }
    function check() {
        if (highlight === "" || highlight !== settingId)
            return;
        // A search result on another tab: show that tab first, then scroll to the row.
        const tab = tabOf();
        // On a page still being made, ask even for the visible one: the page opens on the tab
        // it remembers otherwise.
        if (tab && (!tab.visible || !tab.activateHook)) {
            tab.activate();
            Qt.callLater(flashNow);
        } else {
            flashNow();
        }
    }

    implicitWidth: layout.implicitWidth + Kirigami.Units.largeSpacing * 2
    // A label and its control never end up further apart than a column of cards (see
    // SettingsTab.columnWidth), wherever the row is: a wide card, a page with no tab. Controls
    // that fill the row (a gallery, a canvas) take all the room they are given.
    Layout.maximumWidth: row.wideControls ? -1 : Kirigami.Units.gridUnit * 44
    // A row fills the width it is given, wherever it sits (a card, a column inside one), so its
    // control sits beside the label rather than under it. A page may still say otherwise.
    Layout.fillWidth: true
    // Every row at least one control tall, so a card's rows sit on an even rhythm.
    implicitHeight: Math.max(layout.implicitHeight + Kirigami.Units.smallSpacing * 2, Kirigami.Units.gridUnit * 2.25)
    radius: Kirigami.Units.cornerRadius
    color: flashing || marked ? Qt.rgba(Kirigami.Theme.highlightColor.r, Kirigami.Theme.highlightColor.g,
                                        Kirigami.Theme.highlightColor.b, flashing ? 0.25 : 0.09) : "transparent"
    Behavior on color {
        ColorAnimation { duration: Kirigami.Units.shortDuration }
    }

    Accessible.role: Accessible.Grouping
    Accessible.name: label
    Accessible.description: [marked ? changedText : "", sourceText].filter(t => t !== "").join(". ")

    onHighlightChanged: check()
    Component.onCompleted: {
        findOwners();
        check();
        nameControls(slot, 3);
    }
    onParentChanged: findOwners()
    onMarkedChanged: countOnTab()
    // Layout may place the row after the highlight arrives (a page that just loaded); follow it.
    onYChanged: if (flashing) revealer.reveal(row, Kirigami.Units.largeSpacing)

    Rectangle {
        objectName: "changedBar"
        visible: row.marked
        width: 3
        radius: 1.5
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.topMargin: Kirigami.Units.smallSpacing
        anchors.bottomMargin: Kirigami.Units.smallSpacing
        color: Kirigami.Theme.highlightColor
        Accessible.ignored: true
    }

    ScrollReveal {
        id: revealer
    }

    Timer {
        id: flash
        interval: 2000
    }

    GridLayout {
        id: layout
        anchors.fill: parent
        anchors.leftMargin: Kirigami.Units.smallSpacing
        anchors.rightMargin: Kirigami.Units.smallSpacing
        anchors.topMargin: row.stacked ? Kirigami.Units.smallSpacing : 0
        anchors.bottomMargin: row.stacked ? Kirigami.Units.smallSpacing : 0
        columns: row.stacked ? 2 : 3
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.smallSpacing

        // The icon column is kept on rows without an icon too, so every label in a card starts
        // at the same place.
        Kirigami.Icon {
            id: rowIcon
            objectName: "rowIcon"
            opacity: row.iconName !== "" ? 1 : 0
            visible: !(row.wideControls && row.iconName === "")
            source: row.iconName
            implicitWidth: Kirigami.Units.iconSizes.smallMedium
            implicitHeight: Kirigami.Units.iconSizes.smallMedium
            Layout.alignment: Qt.AlignVCenter
            Accessible.ignored: true
        }
        ColumnLayout {
            id: labelColumn
            spacing: 0
            // Wide controls: the label column shows only when there is a label or a source.
            visible: !row.wideControls || row.label !== "" || row.sourceText !== "" || row.marked
            Layout.fillWidth: !row.wideControls || row.stacked

            RowLayout {
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true
                UqLabel {
                    id: labelText
                    text: row.label
                    readonly property real fullWidth: Math.ceil(labelMetrics.advanceWidth) + 2
                    readonly property bool short: fullWidth <= Kirigami.Units.gridUnit * 14
                    // A short label stays on one line (the controls give way first); a long one
                    // may wrap down to a readable width.
                    wrapMode: short && !row.stacked ? Text.NoWrap : Text.Wrap
                    Layout.fillWidth: true
                    // The text's own width, measured unwrapped: a wrapped Text's implicitWidth
                    // follows its wrapped width, which squeezed short labels a letter a line.
                    // TextMetrics (not a FontMetrics call) so it follows the font once it's set.
                    Layout.maximumWidth: fullWidth
                    Layout.minimumWidth: row.stacked ? 0 : (short ? fullWidth : Kirigami.Units.gridUnit * 10)
                    TextMetrics {
                        id: labelMetrics
                        font: labelText.font
                        text: row.label
                    }
                }
                HelpTip {
                    id: rowHelp
                    objectName: "rowHelp"
                    tip: row.help
                }
                QQC2.ToolButton {
                    id: putBack
                    objectName: "putBack"
                    visible: row.marked
                    enabled: row.canPutBack && row.enabled
                    icon.name: "edit-undo"
                    display: QQC2.AbstractButton.IconOnly
                    flat: true
                    implicitWidth: Kirigami.Units.iconSizes.small + Kirigami.Units.smallSpacing * 2
                    implicitHeight: implicitWidth
                    Accessible.name: "Put back the default: " + row.label
                    Accessible.description: row.changedText
                    QQC2.ToolTip.visible: hovered || activeFocus
                    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                    QQC2.ToolTip.text: Plain.plain(row.changedText + (row.canPutBack ? ". Click to put it back." : ""))
                    onClicked: row.changesOwner.resetSetting(row.changeId)
                }
                // Always there: without it the capped label made this row, and so the label
                // column, stop stretching, and the controls sat just after short labels.
                Item {
                    Layout.fillWidth: true
                }
            }
            RowLayout {
                objectName: "sourceLine"
                visible: row.sourceText !== ""
                spacing: Kirigami.Units.smallSpacing
                Layout.fillWidth: true

                Kirigami.Icon {
                    objectName: "sourceWarning"
                    visible: row.sourceKind === "user_lua"
                    source: "dialog-warning"
                    implicitWidth: Kirigami.Units.iconSizes.small
                    implicitHeight: Kirigami.Units.iconSizes.small
                    Accessible.ignored: true
                }
                UqLabel {
                    objectName: "sourceText"
                    text: row.sourceText
                    wrapMode: Text.Wrap
                    opacity: row.sourceKind === "theme" || row.sourceKind === "default" || row.sourceKind === "profile" ? 0.7 : 1
                    color: row.sourceKind === "error" ? Kirigami.Theme.negativeTextColor : Kirigami.Theme.textColor
                    Layout.fillWidth: true
                }
                QQC2.Button {
                    objectName: "openUserLuaButton"
                    visible: row.sourceKind === "user_lua"
                    enabled: row.userLuaUrl !== ""
                    text: "Open user.lua"
                    icon.name: "document-open"
                    onClicked: {
                        row.openUserLua(row.sourceDetail.line || 0);
                        if (row.opensFiles)
                            Qt.openUrlExternally(row.userLuaUrl);
                    }
                }
                QQC2.Button {
                    objectName: "reapplyButton"
                    visible: row.sourceKind === "runtime"
                    text: "Re-apply"
                    icon.name: "view-refresh"
                    onClicked: row.reapply()
                }
            }
        }
        // Stacked: under the label, lined up with it, as wide as the row allows.
        RowLayout {
            id: slot
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: row.wideControls || row.stacked
            Layout.columnSpan: row.stacked ? 2 : 1
            Layout.leftMargin: row.stacked && rowIcon.visible ? rowIcon.implicitWidth + Kirigami.Units.largeSpacing : 0
            Layout.maximumWidth: row.stacked ? Math.max(0, layout.width - Layout.leftMargin) : -1
        }
    }
}
