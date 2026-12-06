.pragma library

// The uQ mark: a Q whose bowl holds a u. Drawn with a 2D canvas context, centred on the Q's
// bowl at (cx, cy) with bowl radius r and stroke width lw, in one colour. The Q's tail reaches
// 1.3 r from the centre towards the bottom right, still inside the ring's outer edge.
function draw(ctx, cx, cy, r, lw, colour) {
    ctx.strokeStyle = colour;
    ctx.lineWidth = lw;
    ctx.lineCap = "butt";
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, 2 * Math.PI);
    ctx.stroke();
    var a = Math.PI / 4;
    ctx.beginPath();
    ctx.moveTo(cx + Math.cos(a) * r * 0.55, cy + Math.sin(a) * r * 0.55);
    ctx.lineTo(cx + Math.cos(a) * r * 1.3, cy + Math.sin(a) * r * 1.3);
    ctx.stroke();
    // The u: two stems and a half circle.
    var uw = r * 0.62, top = cy - r * 0.38, bot = cy + r * 0.3;
    ctx.lineCap = "square";
    ctx.beginPath();
    ctx.moveTo(cx - uw / 2, top);
    ctx.lineTo(cx - uw / 2, bot - uw / 2);
    ctx.arc(cx, bot - uw / 2, uw / 2, Math.PI, 0, true);
    ctx.moveTo(cx + uw / 2, bot - uw / 2);
    ctx.lineTo(cx + uw / 2, top);
    ctx.stroke();
}

// Fit the mark in a size x size square: the tail ends inside the bowl's outer edge (1.3 r along
// the diagonal is 0.92 r across), so the ring alone sets the extent. The stroke stays crisp at bar
// sizes.
function fit(size) {
    var lw = Math.max(1.5, size * 0.085);
    return { r: size / 2 - lw / 2, cx: size / 2, cy: size / 2, lw: lw };
}
