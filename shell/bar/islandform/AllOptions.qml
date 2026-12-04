// Every island at once (the Bar editor's "All islands" page): one size, one text style for the
// islands that have none of their own, and Reset the bar.
import QtQuick
import QtQuick.Layouts
import "../../core"
import "../../logic/barlayout.js" as L
import "../islands"

ColumnLayout {
    id: box

    // Every island on the bar, in bar order: [{zone, index, key, id}] (BarEditor.qml).
    property var order: []
    spacing: 2

    // Whether the all-islands text has `field` set ("theme" and "mono": the font).
    function allText(field) {
        var t = BarLayout.allText;
        return field === "mono" ? t.font === L.MONO : (field === "theme" ? t.font === null : t[field] === true);
    }
    function allSized(size) {
        var n = 0, on = 0;
        for (var i = 0; i < box.order.length; i++) {
            if (box.order[i].id === L.SEPARATOR)
                continue;
            n++;
            if (L.sizeOf(BarLayout.layout[box.order[i].zone][box.order[i].index]) === size)
                on++;
        }
        return n > 0 && on === n;
    }



    UqText {
        text: "All islands"
        baseBold: true
    }
    UqText {
        text: "Settings for every island. An island can still have its own text and size."
        color: Theme.textMuted
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }

    UqText {
        text: "Size"
        color: Theme.textMuted
        Layout.topMargin: Theme.gapIn
    }
    Flow {
        spacing: 2
        Layout.fillWidth: true
        Repeater {
            model: ["icon", "small", "medium", "large"]
            delegate: MenuRow {
                required property string modelData
                text: L.SIZE_NAMES[modelData]
                detail: box.allSized(modelData) ? "✓" : ""
                Accessible.checkable: true
                Accessible.checked: box.allSized(modelData)
                onActivated: BarLayout.setSizeAll(modelData)
            }
        }
    }
    UqText {
        text: "Islands that don't fit the screen step down a size on their own."
        color: Theme.textMuted
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }

    RowLayout {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        UqText {
            text: "Text"
            color: Theme.textMuted
            Layout.fillWidth: true
        }
        MenuRow {
            visible: !L.isPlainText(BarLayout.allText)
            text: "Use the theme's"
            onActivated: BarLayout.setAllText(null)
        }
    }
    UqText {
        text: "Every island that has no text of its own uses this."
        color: Theme.textMuted
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
    }
    Flow {
        spacing: 2
        Layout.fillWidth: true
        MenuRow {
            text: "Theme font"
            detail: box.allText("theme") ? "✓" : ""
            Accessible.checkable: true
            Accessible.checked: box.allText("theme")
            onActivated: BarLayout.setAllText({ font: null })
        }
        MenuRow {
            text: "Monospace"
            detail: box.allText("mono") ? "✓" : ""
            Accessible.checkable: true
            Accessible.checked: box.allText("mono")
            onActivated: BarLayout.setAllText({ font: L.MONO })
        }
        MenuRow {
            text: "Bold"
            textItem.baseBold: true
            detail: box.allText("bold") ? "✓" : ""
            Accessible.checkable: true
            Accessible.checked: box.allText("bold")
            onActivated: BarLayout.setAllText({ bold: !box.allText("bold") })
        }
        MenuRow {
            text: "Italic"
            textItem.font.italic: true
            detail: box.allText("italic") ? "✓" : ""
            Accessible.checkable: true
            Accessible.checked: box.allText("italic")
            onActivated: BarLayout.setAllText({ italic: !box.allText("italic") })
        }
        MenuRow {
            text: "All capitals"
            detail: box.allText("caps") ? "✓" : ""
            Accessible.checkable: true
            Accessible.checked: box.allText("caps")
            onActivated: BarLayout.setAllText({ caps: !box.allText("caps") })
        }
    }
    UqText {
        text: "Text size"
        color: Theme.textMuted
        Layout.topMargin: Theme.gapIn
    }
    Flow {
        spacing: 2
        Layout.fillWidth: true
        Repeater {
            model: [70, 80, 90, 100, 110, 120, 130, 140, 150]
            delegate: MenuRow {
                required property int modelData
                text: modelData + "%"
                detail: BarLayout.allText.size === modelData ? "✓" : ""
                onActivated: BarLayout.setAllText({ size: modelData })
            }
        }
    }

    MenuRow {
        Layout.fillWidth: true
        Layout.topMargin: Theme.gapIn
        text: "Clear every island's own text"
        detail: "They all follow the text above"
        onActivated: BarLayout.setTextAll(null)
    }

    UqText {
        text: "The bar"
        color: Theme.textMuted
        Layout.topMargin: Theme.gapIn * 2
    }
    MenuRow {
        objectName: "editorReset"
        Layout.fillWidth: true
        text: "Reset the bar"
        detail: "Islands as on a new setup"
        onActivated: BarLayout.reset()
    }
    UqText {
        text: "Undo puts it back as it was."
        color: Theme.textMuted
    }
}
