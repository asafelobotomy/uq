.pragma library

// The button guide's rows (shell/input/PadGuide.qml): what each controller button does, by
// where it sits, as uqpad maps them (crates/uqpad/src/map/table.rs). Xbox names first; a
// PlayStation or Nintendo pad has the same buttons in the same places (Nintendo pads swap A
// and B, so confirm stays the button you expect).

var DESKTOP = [
    ["A", "Enter, or click on the bar and in menus"],
    ["B", "Back (Esc)"],
    ["X", "On-screen keyboard"],
    ["Y", "look=see>do_"],
    ["Right stick", "Move the pointer"],
    ["Left stick", "Scroll"],
    ["RT  /  LT", "Click  /  right-click"],
    ["RB  /  LB", "Next  /  previous (Tab)"],
    ["Start", "App menu"],
    ["Home", "Switch windows"],
    ["Left stick in", "uqRadial: hold, point, let go"],
    ["Tap Select", "Walk the bar"],
    ["Hold both sticks in", "Pause the controller"]
];

var SELECT = [
    ["D-pad", "Focus the window that way"],
    ["Left stick", "Move the window that way"],
    ["A", "Full window, or back"],
    ["B", "Close the window"],
    ["X", "Float or tile"],
    ["Y", "Next layout"],
    ["LB  /  RB", "Workspace before  /  after"],
    ["LT  /  RT", "Send the window there"],
    ["Start", "Power menu"],
    ["Left stick in", "Notifications"],
    ["Right stick in", "Quick settings"]
];

var KEYBOARD = [
    ["D-pad", "Move between keys"],
    ["A", "Type the key"],
    ["B", "Close the keyboard"],
    ["X", "Backspace"],
    ["Y", "Space"],
    ["LB  /  RB", "Cursor left  /  right"],
    ["LT (hold)", "Shift"],
    ["Right stick in", "Letters or symbols"],
    ["Start", "Enter"]
];
