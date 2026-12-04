import QtQuick
import QtTest
import "../../shell/core"

// UqPick is the one look for a choice in every shell menu, list, tab row and picker: solid with
// a frame when selected, the same fill and frame seen through under the pointer or the keyboard.
TestCase {
    name: "uqpick"
    when: windowShown
    width: 200
    height: 100

    Component {
        id: c
        UqPick { width: 100; height: 30 }
    }

    function cleanup() {
        Settings.values = ({});
    }

    function make(props) {
        // No fade, so a colour can be compared at once.
        Settings.values = ({ ui: { reduce_motion: true } });
        return createTemporaryObject(c, this, props || {});
    }

    function test_at_rest_it_is_bare() {
        var p = make();
        verify(Qt.colorEqual(p.color, "transparent"));
        compare(p.border.width, 0);
        verify(Qt.colorEqual(p.ink, Theme.text));
        compare(p.radius, Theme.radiusControl);
    }

    function test_selected_is_solid_with_a_frame() {
        var p = make({ selected: true });
        verify(Qt.colorEqual(p.color, Theme.selectFill));
        compare(p.color.a, 1);
        verify(Qt.colorEqual(p.border.color, Theme.selectFrame));
        compare(p.border.width, Theme.selectFrameWidth);
        verify(Qt.colorEqual(p.ink, Theme.selectText));
        // The frame differs from the fill, or it would not show.
        verify(!Qt.colorEqual(Theme.selectFrame, Theme.selectFill));
    }

    function test_hover_is_the_selected_look_seen_through() {
        var p = make({ hovered: true });
        compare(p.color.r, Theme.selectFill.r);
        compare(p.color.g, Theme.selectFill.g);
        compare(p.color.b, Theme.selectFill.b);
        verify(p.color.a > 0 && p.color.a < 0.5);
        compare(p.border.color.r, Theme.selectFrame.r);
        verify(p.border.color.a > 0 && p.border.color.a < 1);
        compare(p.border.width, Theme.selectFrameWidth);
        // Text stays the surface's own: the fill is mostly see-through.
        verify(Qt.colorEqual(p.ink, Theme.text));
    }

    function test_hover_over_a_resting_colour_tints_it() {
        var p = make({ hovered: true, rest: Theme.surfaceAlt });
        compare(p.color.a, 1);
        verify(Qt.colorEqual(p.color, Qt.tint(Theme.surfaceAlt, Theme.hoverFill)));
        p.hovered = false;
        verify(Qt.colorEqual(p.color, Theme.surfaceAlt));
    }

    function test_the_keyboard_looks_like_hover_with_a_full_frame() {
        var p = make({ focused: true });
        verify(Qt.colorEqual(p.border.color, Theme.accent));
        compare(p.border.width, 2);
        // The wash is a child that snaps, so focus changes in hidden popups cost no frames.
        verify(Qt.colorEqual(p.color, "transparent"));
        verify(p.keyWash);
        verify(Qt.colorEqual(p.children[0].color, Theme.hoverFill));
    }

    function test_a_selected_row_under_the_cursor_gets_a_stronger_frame() {
        var p = make({ selected: true, hovered: true });
        verify(Qt.colorEqual(p.color, Theme.selectFill));
        verify(Qt.colorEqual(p.border.color, Theme.text));
    }

    function test_a_row_that_cannot_be_chosen_never_lights() {
        var p = make({ hovered: true, focused: true, usable: false });
        verify(Qt.colorEqual(p.color, "transparent"));
        compare(p.border.width, 0);
        verify(!p.keyWash);
    }

    function test_reduce_motion_snaps_the_fade() {
        var p = make();
        p.hovered = true;
        verify(Qt.colorEqual(p.color, Theme.hoverFill));
    }
}
