// The page list, grouped under category headings. A category with no pages has no heading,
// since headings come from the pages themselves. Arrow keys move, Enter or Space opens. In a
// narrow window (`compact`) it is a column of icons: each page's name in its tooltip, and a thin
// rule between categories in place of their headings.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import "components"

QQC2.ScrollView {
    id: sidebar

    /// `[{id, name, icon, category, categoryName}]`, already in category order.
    property var pages: []
    /// The id of the page on show.
    property string current
    /// The ids of the pages with settings that aren't at their default, marked with a dot.
    property var changedPages: []
    /// Icons only, for a narrow window.
    property bool compact: false
    /// The width it wants: room for the names, or for an icon.
    readonly property real wantedWidth: compact
        ? Kirigami.Units.iconSizes.smallMedium + Kirigami.Units.largeSpacing * 4
        : Kirigami.Units.gridUnit * 12

    // Compact: no scroll bar eating the narrow column (the wheel and the keys still scroll).
    QQC2.ScrollBar.vertical.policy: compact ? QQC2.ScrollBar.AlwaysOff : QQC2.ScrollBar.AsNeeded
    readonly property ListModel pageModel: ListModel {}
    signal chosen(string pageId)
    /// The person is probably about to open `pageId` (the pointer rests on it, it was pressed,
    /// or the keyboard moved to it): Settings gets it ready.
    signal leaning(string pageId)

    function indexOf(id) {
        for (let i = 0; i < pageModel.count; ++i) {
            if (pageModel.get(i).pageId === id)
                return i;
        }
        return -1;
    }

    onPagesChanged: {
        pageModel.clear();
        for (const p of pages)
            pageModel.append({ pageId: p.id, name: p.name, iconName: p.icon, categoryName: p.categoryName });
        list.currentIndex = indexOf(current);
    }
    onCurrentChanged: list.currentIndex = indexOf(current)

    function openCurrent() {
        if (list.currentIndex >= 0)
            chosen(pageModel.get(list.currentIndex).pageId);
    }

    ListView {
        id: list

        model: pageModel
        focus: true
        activeFocusOnTab: true
        keyNavigationEnabled: true
        clip: true
        Accessible.role: Accessible.List
        Accessible.name: "Settings pages"

        onCurrentIndexChanged: {
            if (list.activeFocus && list.currentIndex >= 0)
                sidebar.leaning(sidebar.pageModel.get(list.currentIndex).pageId);
        }
        Keys.onReturnPressed: sidebar.openCurrent()
        Keys.onEnterPressed: sidebar.openCurrent()
        Keys.onSpacePressed: sidebar.openCurrent()

        // Each category's heading is drawn by its first page's row, not with ListView's
        // sections: a section heading is worked out as the rows are made, and opening the window
        // on a page further down (`--page`) made a second heading above that page.
        delegate: Column {
            id: row
            required property int index
            required property string pageId
            required property string name
            required property string iconName
            required property string categoryName
            readonly property bool firstOfCategory: index === 0
                || sidebar.pageModel.get(index - 1).categoryName !== categoryName

            width: ListView.view.width

            Item {
                id: heading
                visible: row.firstOfCategory
                width: parent.width
                height: visible ? (sidebar.compact ? Kirigami.Units.largeSpacing * 2 : headingText.implicitHeight) : 0
                Accessible.role: Accessible.Heading
                Accessible.name: row.categoryName

                UqLabel {
                    id: headingText
                    objectName: "categoryHeading"
                    visible: !sidebar.compact
                    width: parent.width
                    topPadding: Kirigami.Units.largeSpacing
                    bottomPadding: Kirigami.Units.smallSpacing
                    leftPadding: Kirigami.Units.largeSpacing
                    text: row.categoryName
                    font.bold: true
                    opacity: 0.7
                    elide: Text.ElideRight
                    Accessible.ignored: true
                }
                Kirigami.Separator {
                    visible: sidebar.compact
                    anchors.centerIn: parent
                    width: parent.width - Kirigami.Units.largeSpacing * 2
                }
            }

            QQC2.ItemDelegate {
                id: item
                readonly property string pageId: row.pageId
                readonly property string name: row.name
                readonly property string iconName: row.iconName
                readonly property bool changed: sidebar.changedPages.indexOf(row.pageId) >= 0

                width: parent.width
                highlighted: row.ListView.isCurrentItem
                focusPolicy: Qt.NoFocus
                background: UqPick {
                    selected: item.highlighted
                    hovered: item.hovered
                }
                Accessible.role: Accessible.ListItem
                Accessible.name: name
                Accessible.selected: pageId === sidebar.current
                Accessible.description: item.changed ? "Has changed settings" : ""
                onHoveredChanged: {
                    if (item.hovered)
                        sidebar.leaning(pageId);
                }
                onPressed: sidebar.leaning(pageId)
                onClicked: {
                    list.currentIndex = row.index;
                    sidebar.chosen(pageId);
                }
                QQC2.ToolTip.visible: sidebar.compact && item.hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                QQC2.ToolTip.text: item.name
                contentItem: RowLayout {
                    spacing: Kirigami.Units.smallSpacing
                    Kirigami.Icon {
                        source: item.iconName
                        implicitWidth: Kirigami.Units.iconSizes.smallMedium
                        implicitHeight: Kirigami.Units.iconSizes.smallMedium
                        Layout.alignment: sidebar.compact ? Qt.AlignHCenter : Qt.AlignLeft
                        Layout.preferredWidth: implicitWidth
                        Layout.preferredHeight: implicitHeight
                        Accessible.ignored: true
                    }
                    UqLabel {
                        visible: !sidebar.compact
                        text: item.name
                        elide: Text.ElideRight
                        highlighted: item.highlighted
                        Layout.fillWidth: true
                        Accessible.ignored: true
                    }
                    ChangedDot {
                        objectName: "changedDot"
                        visible: item.changed && !sidebar.compact
                        onHighlight: item.highlighted
                        Layout.rightMargin: Kirigami.Units.smallSpacing
                    }
                }
                ChangedDot {
                    visible: item.changed && sidebar.compact
                    onHighlight: item.highlighted
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.margins: Kirigami.Units.smallSpacing
                }
            }
        }
    }
}
