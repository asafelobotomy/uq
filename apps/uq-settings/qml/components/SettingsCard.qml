// A group of related settings on a SettingsTab: an icon and a short title over its rows, on a
// raised surface. `wide` makes it span both columns of the tab; its plain rows (SettingRow and
// its kin) then go two to a line, and anything else in it (a list, a table) spans the whole width.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Rectangle {
    id: card

    property string title: ""
    property string iconName: ""
    /// A one-line explanation of the whole group, shown as a "?" by the title.
    property string help: ""
    /// Span both columns of the tab.
    property bool wide: false
    /// Controls beside the title (a Refresh button, an Add button).
    property alias actions: actionsRow.data
    default property alias content: body.data
    /// Marks this as a card for CardFlow, which places only cards.
    readonly property bool isSettingsCard: true

    Layout.fillWidth: true
    // A card is as tall as its rows, so a short card beside a tall one has no empty space inside.
    Layout.alignment: Qt.AlignTop
    // Never more columns than the grid has: in one column (a narrow window), a span of 2 made
    // the grid lay this card over its neighbours.
    Layout.columnSpan: card.wide && card.parent && card.parent.columns > 1 ? card.parent.columns : 1
    implicitWidth: Math.max(body.implicitWidth, head.implicitWidth) + Kirigami.Units.largeSpacing * 4
    implicitHeight: col.implicitHeight + Kirigami.Units.largeSpacing * 3

    radius: Kirigami.Units.cornerRadius * 2
    color: Kirigami.Theme.alternateBackgroundColor
    border.width: 1
    border.color: Qt.rgba(Kirigami.Theme.textColor.r, Kirigami.Theme.textColor.g, Kirigami.Theme.textColor.b, 0.08)

    Accessible.role: Accessible.Grouping
    Accessible.name: card.title

    // Measures a header button's height for the header (never shown).
    QQC2.Button {
        id: buttonProbe
        visible: false
        icon.name: "view-refresh"
        text: "Refresh"
        Accessible.ignored: true
    }

    ColumnLayout {
        id: col
        anchors.fill: parent
        anchors.leftMargin: Kirigami.Units.largeSpacing * 2
        anchors.rightMargin: Kirigami.Units.largeSpacing * 2
        anchors.topMargin: Kirigami.Units.largeSpacing * 1.5
        anchors.bottomMargin: Kirigami.Units.largeSpacing * 1.5
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            id: head
            visible: card.title !== "" || actionsRow.children.length > 0
            spacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true
            // As tall as a button, with or without header buttons, so the titles and dividers
            // of two cards side by side line up.
            Layout.minimumHeight: buttonProbe.implicitHeight

            Kirigami.Icon {
                visible: card.iconName !== ""
                source: card.iconName
                implicitWidth: Kirigami.Units.iconSizes.smallMedium
                implicitHeight: Kirigami.Units.iconSizes.smallMedium
                Accessible.ignored: true
            }
            UqLabel {
                text: card.title
                font.bold: true
                elide: Text.ElideRight
                Accessible.role: Accessible.Heading
                Layout.fillWidth: true
            }
            HelpTip {
                tip: card.help
            }
            RowLayout {
                id: actionsRow
                // No gap after the "?" when there are no buttons, so it sits at the card's edge.
                visible: actionsRow.children.length > 0
                spacing: Kirigami.Units.smallSpacing
            }
        }
        Kirigami.Separator {
            visible: head.visible && card.title !== ""
            opacity: 0.5
            Layout.fillWidth: true
            Layout.bottomMargin: Kirigami.Units.smallSpacing
        }
        GridLayout {
            id: body
            // Two rows to a line in a card spanning both columns of the tab, and only while each
            // would get a useful width; otherwise one.
            readonly property int rowColumns: card.wide && card.parent && card.parent.columns > 1 ? 2 : 1
            Layout.alignment: Qt.AlignTop
            columns: body.rowColumns
            columnSpacing: Kirigami.Units.largeSpacing * 2
            rowSpacing: Kirigami.Units.smallSpacing
            Layout.fillWidth: true

            // A plain row takes one cell; everything else spans the line, as it did in the one
            // column this grid replaced.
            function arrange() {
                for (let i = 0; i < body.children.length; i++) {
                    const c = body.children[i];
                    if (!c || c.Layout === undefined)
                        continue;
                    c.Layout.columnSpan = c.isSettingRow === true ? 1 : body.rowColumns;
                    // Rows keep filling their cell unless the page said otherwise.
                    if (body.rowColumns > 1 && c.isSettingRow === true && !c.Layout.fillWidth)
                        c.Layout.fillWidth = true;
                }
            }
            onChildrenChanged: Qt.callLater(body.arrange)
            onRowColumnsChanged: Qt.callLater(body.arrange)
            Component.onCompleted: body.arrange()
        }
        // A card stretched to its neighbour's height keeps its rows at the top.
        Item {
            Layout.fillHeight: true
        }
    }
}
