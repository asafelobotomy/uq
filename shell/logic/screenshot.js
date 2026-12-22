.pragma library

// The screenshot preview's pure rules (ShotPreview.qml owns the window, the timer and the
// processes). `uq-screenshot` hands the shell the saved file's path over IPC; nothing from the
// path is ever put in a shell command line (the processes get it as a separate argument).

var SHOW_MS = 12000;

// An absolute path to a PNG with no ".." part and no control characters.
function validPath(p) {
    if (typeof p !== "string" || p.length < 2 || p.length > 4096)
        return false;
    if (p.charAt(0) !== "/" || !/\.png$/i.test(p))
        return false;
    if (/[\u0000-\u001f\u007f]/.test(p))
        return false;
    return p.split("/").indexOf("..") < 0;
}

// The file as an Image `source`.
function fileUrl(p) {
    return "file://" + encodeURI(p).replace(/#/g, "%23").replace(/\?/g, "%3F");
}

function baseName(p) {
    var i = String(p).lastIndexOf("/");
    return i < 0 ? String(p) : String(p).slice(i + 1);
}

// "/home/me/Pictures/Screenshots/x.png" -> "~/Pictures/Screenshots" (the folder, for the caption).
function folderLabel(p, home) {
    var i = String(p).lastIndexOf("/");
    var dir = i <= 0 ? "/" : String(p).slice(0, i);
    if (home && (dir === home || dir.indexOf(home + "/") === 0))
        return "~" + dir.slice(home.length);
    return dir;
}

// A finished recording: the video and a still of its first frame (an absolute .png path, or ""
// when there is none). Null for a path that isn't a video.
function showVideo(path, thumb) {
    if (!/^\//.test(String(path)) || !/\.(mp4|mkv|webm)$/i.test(String(path)))
        return null;
    if (!validPath(String(path).replace(/\.(mp4|mkv|webm)$/i, ".png")))
        return null;
    return { path: path, copied: false, video: true, thumb: validPath(thumb) ? thumb : "" };
}

// A new capture. Returns the preview state, or null for a path that isn't one (state unchanged).
// `copied` is whether the script already put the image on the clipboard.
function show(path, copied) {
    if (!validPath(path))
        return null;
    return { path: path, copied: copied === true || copied === "copied" || copied === "1" };
}

// The caption's status line.
function status(state, discarded, failed) {
    if (discarded)
        return "Discarded";
    if (failed)
        return "Couldn't copy, is wl-clipboard installed?";
    if (state.video)
        return state.copied ? "Recording copied" : "Recording saved";
    return state.copied ? "Copied to clipboard" : "Saved";
}

// The clipboard for a capture: a picture goes as the image, a video as the file itself
// (text/uri-list, which file managers and chat apps paste as an attachment).
function copyCommand(state) {
    if (state.video)
        return ["sh", "-c", "printf '%s\\r\\n' \"$1\" | exec wl-copy --type text/uri-list >/dev/null 2>&1",
                "sh", fileUrl(state.path)];
    return ["sh", "-c", "exec wl-copy --type image/png < \"$1\" >/dev/null 2>&1", "sh", state.path];
}

// "c.png in ~/Pictures/Screenshots" (the caption's second line).
function where(p, home) {
    return baseName(p) + " in " + folderLabel(p, home);
}

// The image viewer's command for the capture: open it, or (markup) open it straight in Mark up.
// The path is its own argument, after "--" so a name starting with "-" stays a name.
var VIEWER = "uqview";
function viewerCommand(p, markup) {
    return markup ? [VIEWER, "--markup", p] : [VIEWER, "--", p];
}

// A recording opens in the media player.
var PLAYER = "reelo";
function playerCommand(p) {
    return [PLAYER, "--", p];
}

// Reads the capture's text and codes; the shell's FoundCard shows them.
function readCommand(p) {
    return ["uqctl", "read", "file", "--", p];
}

// What `uqctl read` found, as FoundCard draws it: { title, note, text, codes, color }. `codes` get the
// line to show and whether it can be opened. Null when it isn't what `uqctl read` sends.
function found(json) {
    var f = null;
    try {
        f = JSON.parse(json);
    } catch (e) {
        return null;
    }
    if (!f || typeof f !== "object" || !Array.isArray(f.codes))
        return null;
    var text = typeof f.text === "string" ? f.text : "";
    var codes = f.codes.filter(function (c) { return c && typeof c.data === "string" && c.data !== ""; }).map(function (c) {
        var link = c.kind === "link" && /^https?:\/\//i.test(c.data);
        return { kind: link ? "link" : c.kind === "wifi" ? "wifi" : "text", data: c.data,
                 secret: typeof c.secret === "string" ? c.secret : "",
                 heading: link ? "Link to " + c.name : c.kind === "wifi" ? "Wi-Fi: " + c.name : "QR code" };
    });
    var note = "";
    if (text === "" && f.missing === "tesseract")
        note = "To copy text too, install tesseract and tesseract-data-eng (or your language's data).";
    else if (text === "" && f.missing === "languages")
        note = "To copy text too, install tesseract-data-eng (or your language's data).";
    var color = /^#[0-9a-f]{6}$/i.test(f.color || "") ? f.color : "";
    var title = color !== "" ? (f.copied === "color" ? "Colour copied" : "The colour couldn't be copied") : f.copied === "code" ? "QR code copied" : f.copied === "text" ? "Text copied"
        : codes.length > 0 || text !== "" ? "Found, but it couldn't be copied" : note !== "" ? "Text can't be read yet" : "No text found there";
    return { title: title, note: note, text: text, codes: codes, color: color, copied: f.copied || "" };
}
