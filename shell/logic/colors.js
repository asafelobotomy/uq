.pragma library

// A picked colour in the ways people write one.

// "#rrggbb" -> [{label, text}], [] for anything else.
function written(hex) {
    var m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(String(hex || ""));
    if (!m)
        return [];
    var r = parseInt(m[1], 16), g = parseInt(m[2], 16), b = parseInt(m[3], 16);
    var hi = Math.max(r, g, b) / 255, lo = Math.min(r, g, b) / 255, d = hi - lo, l = (hi + lo) / 2;
    var h = d === 0 ? 0 : hi === r / 255 ? ((g - b) / 255 / d + 6) % 6 : hi === g / 255 ? (b - r) / 255 / d + 2 : (r - g) / 255 / d + 4;
    var s = d === 0 ? 0 : d / (1 - Math.abs(2 * l - 1));
    return [
        { label: "Hex", text: String(hex).toLowerCase() },
        { label: "RGB", text: "rgb(" + r + ", " + g + ", " + b + ")" },
        { label: "HSL", text: "hsl(" + Math.round(h * 60) % 360 + ", " + Math.round(s * 100) + "%, " + Math.round(l * 100) + "%)" }
    ];
}
