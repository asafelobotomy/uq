import QtQuick
import "../shell/logic/mark.js" as Mark

// Draws the boot splash's still parts for Plymouth (uq-boot-splash runs it with `qml`,
// QT_QPA_PLATFORM=offscreen): the theme background with a uQ wallpaper in a rounded card, the
// uQ wordmark under it, and the progress dot. Plymouth's script (splash/uq.script) adds the
// moving parts and the words. Design: "Framed", picked 2026-12-13.
//
//   qml Render.qml -- OUT_DIR WIDTH HEIGHT BG SURFACE BORDER TEXT ACCENT [WALLPAPER]
//
// WALLPAPER is one of uQ's own generated wallpapers; without one the card shows the uQ mark on
// the theme's surface colour. Writes OUT_DIR/background.png and OUT_DIR/dot.png, then quits
// (exit 1 if a picture could not be written).
Window {
    id: win

    readonly property var args: {
        const a = Qt.application.arguments;
        const i = a.indexOf("--");
        return i < 0 ? [] : a.slice(i + 1);
    }
    readonly property string outDir: args[0] || "."
    readonly property real s: height / 1080
    readonly property color bg: args[3] || "#1f1f22"
    readonly property color surface: args[4] || "#2b2b2e"
    readonly property color border: args[5] || "#5a5a5d"
    readonly property color ink: args[6] || "#e3e3e6"
    readonly property color accent: args[7] || "#8ab4f8"
    readonly property string wallpaper: args[8] || ""

    width: parseInt(args[1]) || 1920
    height: parseInt(args[2]) || 1080
    visible: true
    color: bg

    // One canvas draws it all (no shader effects: this runs offscreen in software).
    Canvas {
        id: scene
        anchors.fill: parent
        renderStrategy: Canvas.Immediate
        property bool ready: !win.wallpaper || isImageLoaded("file://" + win.wallpaper)

        function rounded(ctx, x, y, w, h, r) {
            ctx.beginPath();
            ctx.moveTo(x + r, y);
            ctx.arcTo(x + w, y, x + w, y + h, r);
            ctx.arcTo(x + w, y + h, x, y + h, r);
            ctx.arcTo(x, y + h, x, y, r);
            ctx.arcTo(x, y, x + w, y, r);
            ctx.closePath();
        }

        Component.onCompleted: if (win.wallpaper) loadImage("file://" + win.wallpaper)
        onImageLoaded: { ready = true; requestPaint(); }

        onPaint: {
            const ctx = getContext("2d");
            const s = win.s;
            ctx.reset();
            ctx.fillStyle = win.bg;
            ctx.fillRect(0, 0, width, height);
            const cw = 760 * s, ch = 428 * s, r = 22 * s;
            const cx = (width - cw) / 2, cy = height * 0.40 - ch / 2;
            // The card's shadow.
            ctx.save();
            ctx.shadowColor = Qt.rgba(0, 0, 0, 0.5);
            ctx.shadowBlur = 56 * s;
            ctx.shadowOffsetY = 18 * s;
            ctx.fillStyle = win.surface;
            rounded(ctx, cx, cy, cw, ch, r);
            ctx.fill();
            ctx.restore();
            // The wallpaper, cropped to fill the card.
            ctx.save();
            rounded(ctx, cx, cy, cw, ch, r);
            ctx.clip();
            ctx.fillStyle = win.surface;
            ctx.fillRect(cx, cy, cw, ch);
            if (win.wallpaper) {
                const img = "file://" + win.wallpaper;
                ctx.drawImage(img, cx, cy, cw, ch);
            } else {
                const f = Mark.fit(ch * 0.5);
                Mark.draw(ctx, cx + cw / 2 - ch * 0.25 + f.cx, cy + ch * 0.25 + f.cy - 0, f.r, f.lw, win.accent);
            }
            ctx.restore();
            ctx.lineWidth = Math.max(1, s);
            ctx.strokeStyle = win.border;
            rounded(ctx, cx - 0.5, cy - 0.5, cw + 1, ch + 1, r + 0.5);
            ctx.stroke();
            // The wordmark: the uQ mark and "uQ".
            const m = 54 * s, gap = 17 * s;
            ctx.font = "500 " + Math.round(42 * s) + "px Inter";
            const tw = ctx.measureText("uQ").width;
            const wx = (width - (m + gap + tw)) / 2, wy = height * 0.70;
            const f = Mark.fit(m);
            Mark.draw(ctx, wx + f.cx, wy - m / 2 + f.cy, f.r, f.lw, win.ink);
            ctx.fillStyle = win.ink;
            ctx.textBaseline = "middle";
            ctx.fillText("uQ", wx + m + gap, wy - 2 * s);
        }
    }

    Rectangle {
        id: dot
        x: -100
        width: Math.round(10 * win.s)
        height: width
        radius: width / 2
        color: win.accent
        antialiasing: true
        layer.enabled: true
    }

    property int failed: 0

    function save(item, name, next) {
        item.grabToImage(function (r) {
            if (!r.saveToFile(win.outDir + "/" + name))
                win.failed++;
            next();
        });
    }

    Timer {
        // Let the canvases paint and the effects settle before grabbing.
        interval: 400
        running: scene.ready
        onRunningChanged: if (running) scene.requestPaint()
        onTriggered: win.save(scene, "background.png", () => win.save(dot, "dot.png", () => Qt.exit(win.failed ? 1 : 0)))
    }
}
