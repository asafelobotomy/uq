import QtQuick
import QtTest
import "../../shell/logic/screenshot.js" as S

TestCase {
    name: "screenshot"

    function test_valid_paths() {
        verify(S.validPath("/home/me/Pictures/Screenshots/Screenshot_20261117_101500.png"));
        verify(S.validPath("/tmp/a b #1 é.PNG"));
        var bad = ["", "x.png", "relative/a.png", "/a/b.jpg", "/a/../etc/x.png", "/a/\nb.png", "/", null, undefined, 5, {}];
        for (var i = 0; i < bad.length; i++)
            verify(!S.validPath(bad[i]), String(bad[i]));
    }

    function test_file_url_escapes() {
        compare(S.fileUrl("/a/b c#d?e.png"), "file:///a/b%20c%23d%3Fe.png");
    }

    function test_show() {
        compare(S.show("/a/b.png", "copied"), { path: "/a/b.png", copied: true });
        compare(S.show("/a/b.png", ""), { path: "/a/b.png", copied: false });
        compare(S.show("/etc/passwd", "copied"), null);
    }

    function test_found() {
        var link = { data: "https://example.org/a", kind: "link", name: "example.org", secret: "" };
        var f = S.found(JSON.stringify({ text: "Scan to join", codes: [link, { data: "WIFI:S:Cafe;;", kind: "wifi", name: "Cafe", secret: "x" }], missing: "", copied: "code" }));
        compare(f.title, "QR code copied");
        compare(f.codes.map(function (c) { return c.heading; }), ["Link to example.org", "Wi-Fi: Cafe"]);
        // Only a web address is ever offered to open, whatever the kind says.
        link.data = "file:///etc/passwd";
        compare(S.found(JSON.stringify({ text: "", codes: [link], missing: "", copied: "code" })).codes[0].kind, "text");
        compare(S.found(JSON.stringify({ text: "hi", codes: [], missing: "", copied: "text" })).title, "Text copied");
        compare(S.found(JSON.stringify({ text: "", codes: [], missing: "", copied: "" })).title, "No text found there");
        verify(S.found(JSON.stringify({ text: "", codes: [], missing: "tesseract", copied: "" })).note.indexOf("tesseract-data-eng") > 0);
        compare(S.found("nope"), null);
        compare(S.found("{}"), null);
        compare(S.readCommand("/a/-b.png"), ["uqctl", "read", "file", "--", "/a/-b.png"]);
    }

    function test_labels() {
        compare(S.baseName("/a/b/c.png"), "c.png");
        compare(S.folderLabel("/home/me/Pictures/Screenshots/c.png", "/home/me"), "~/Pictures/Screenshots");
        compare(S.folderLabel("/home/meow/c.png", "/home/me"), "/home/meow");
        compare(S.folderLabel("/c.png", "/home/me"), "/");
        compare(S.status({ copied: true }, false, false), "Copied to clipboard");
        compare(S.status({ copied: false }, false, false), "Saved");
        compare(S.status({ copied: true }, true, false), "Discarded");
        verify(S.status({ copied: false }, false, true).indexOf("Couldn't copy") === 0);
    }

    function test_viewer() {
        compare(S.where("/home/me/Pictures/Screenshots/c.png", "/home/me"), "c.png in ~/Pictures/Screenshots");
        compare(S.viewerCommand("/a/-b.png", false), ["uqview", "--", "/a/-b.png"]);
        compare(S.viewerCommand("/a/b c.png", true), ["uqview", "--markup", "/a/b c.png"]);
    }

    function test_video() {
        compare(S.showVideo("/v/Recording_1.mp4", "/run/user/1/uq-record-1.png"),
                { path: "/v/Recording_1.mp4", copied: false, video: true, thumb: "/run/user/1/uq-record-1.png" });
        compare(S.showVideo("/v/r.webm", "").thumb, "");
        compare(S.showVideo("/v/r.mkv", "../x.png").thumb, "");
        compare(S.showVideo("/v/r.png", ""), null);
        compare(S.showVideo("v/r.mp4", ""), null);
        compare(S.showVideo("/v/../r.mp4", ""), null);
        compare(S.status({ video: true, copied: false }, false, false), "Recording saved");
        compare(S.status({ video: true, copied: true }, false, false), "Recording copied");
        compare(S.playerCommand("/v/-r.mp4"), ["reelo", "--", "/v/-r.mp4"]);
        var c = S.copyCommand({ video: true, path: "/v/a b.mp4" });
        compare(c[c.length - 1], "file:///v/a%20b.mp4");
        verify(c[2].indexOf("text/uri-list") > 0);
        compare(S.copyCommand({ path: "/p/a.png" }).slice(3), ["sh", "/p/a.png"]);
    }
}
