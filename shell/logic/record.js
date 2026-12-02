.pragma library

// The screen recording's pure rules (services/Recording.qml reads the state, the Status island
// shows it). `uq-record start` writes $XDG_RUNTIME_DIR/uq-record.state while it records:
//   pid=<recorder pid>
//   file=<absolute path of the video>
//   started=<milliseconds since the epoch>
// and removes it when the recording ends.

var VIDEO_EXT = /\.(mp4|mkv|webm)$/i;

// An absolute path to a video with no ".." part and no control characters.
function validVideo(p) {
    if (typeof p !== "string" || p.length < 2 || p.length > 4096)
        return false;
    if (p.charAt(0) !== "/" || !VIDEO_EXT.test(p))
        return false;
    if (/[\u0000-\u001f\u007f]/.test(p))
        return false;
    return p.split("/").indexOf("..") < 0;
}

// The state file's text as {pid, file, started}, or null when it isn't a recording.
function parse(text) {
    if (typeof text !== "string")
        return null;
    var out = {};
    var lines = text.split("\n");
    for (var i = 0; i < lines.length; i++) {
        var eq = lines[i].indexOf("=");
        if (eq > 0)
            out[lines[i].slice(0, eq)] = lines[i].slice(eq + 1);
    }
    var pid = Number(out.pid), started = Number(out.started);
    if (!/^[0-9]+$/.test(out.pid || "") || pid < 2 || !validVideo(out.file))
        return null;
    if (!/^[0-9]+$/.test(out.started || "") || started <= 0)
        return null;
    return { pid: pid, file: out.file, started: started };
}

// How long it has been recording: "0:07", "12:30", "1:02:03".
function clock(ms) {
    var s = Math.max(0, Math.floor(Number(ms) / 1000) || 0);
    var h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, sec = s % 60;
    var ss = (sec < 10 ? "0" : "") + sec;
    if (h > 0)
        return h + ":" + (m < 10 ? "0" : "") + m + ":" + ss;
    return m + ":" + ss;
}

// What a screen reader says for the bar's button.
function spoken(ms) {
    return "Recording the screen, " + clock(ms) + ". Stop recording";
}
