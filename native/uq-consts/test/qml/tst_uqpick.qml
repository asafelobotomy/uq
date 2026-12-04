// Tests for the generated UqPick: the one look for a choice in a menu, list or picker.
import QtQuick
import QtTest

TestCase {
    name: "UqPick"

    UqPick { id: rest }
    UqPick { id: chosen; selected: true }
    UqPick { id: under; hovered: true }
    UqPick { id: chip; hovered: true; rest: Theme.surfaceAlt }
    UqPick { id: keyed; focused: true }
    UqPick { id: off; hovered: true; focused: true; usable: false }

    function test_the_theme_marks_a_choice() {
        compare(Theme.selectFill, Theme.accent)
        compare(Theme.selectText, Theme.accentText)
        verify(!Qt.colorEqual(Theme.selectFrame, Theme.selectFill))
        compare(Theme.hoverFill.a, Theme.seeThrough(Theme.accent, 0.22).a)
        compare(Theme.selectFrameWidth, 1)
    }

    function test_at_rest_it_is_bare() {
        verify(Qt.colorEqual(rest.color, "transparent"))
        compare(rest.border.width, 0)
        compare(rest.radius, Theme.radiusControl)
        verify(Qt.colorEqual(rest.ink, Theme.text))
    }

    function test_selected_is_solid_with_a_frame() {
        verify(Qt.colorEqual(chosen.color, Theme.selectFill))
        verify(Qt.colorEqual(chosen.border.color, Theme.selectFrame))
        compare(chosen.border.width, 1)
        verify(Qt.colorEqual(chosen.ink, Theme.selectText))
    }

    function test_hover_is_that_look_seen_through() {
        tryVerify(function () { return Qt.colorEqual(under.color, Theme.hoverFill) })
        verify(Qt.colorEqual(under.border.color, Theme.hoverFrame))
        compare(under.border.width, 1)
        tryVerify(function () { return Qt.colorEqual(chip.color, Qt.tint(Theme.surfaceAlt, Theme.hoverFill)) })
    }

    function test_the_keyboard_gets_a_full_frame() {
        verify(Qt.colorEqual(keyed.border.color, Theme.accent))
        compare(keyed.border.width, 2)
        verify(keyed.keyWash)
    }

    function test_a_row_that_cannot_be_chosen_never_lights() {
        verify(Qt.colorEqual(off.color, "transparent"))
        compare(off.border.width, 0)
    }
}
