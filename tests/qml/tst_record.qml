import QtQuick
import QtTest
import "../../shell/logic/record.js" as R

TestCase {
    name: "record"

    function test_parse() {
        compare(R.parse("pid=4242\nfile=/home/me/Videos/Screencasts/Recording_1.mp4\nstarted=1764684000000\n"),
                { pid: 4242, file: "/home/me/Videos/Screencasts/Recording_1.mp4", started: 1764684000000 });
        compare(R.parse(""), null);
        compare(R.parse(null), null);
        compare(R.parse("pid=1\nfile=/a.mp4\nstarted=5\n"), null);
        compare(R.parse("pid=x\nfile=/a.mp4\nstarted=5\n"), null);
        compare(R.parse("pid=10\nfile=a.mp4\nstarted=5\n"), null);
        compare(R.parse("pid=10\nfile=/a/../b.mp4\nstarted=5\n"), null);
        compare(R.parse("pid=10\nfile=/a.png\nstarted=5\n"), null);
        compare(R.parse("pid=10\nfile=/a.mp4\nstarted=-5\n"), null);
        compare(R.parse("pid=10\nfile=/a.mp4\n"), null);
    }

    function test_valid_video() {
        verify(R.validVideo("/a/b c.MKV"));
        verify(R.validVideo("/a/b.webm"));
        verify(!R.validVideo("/a/b.mp4\n"));
        verify(!R.validVideo("/a/b.gif"));
    }

    function test_clock() {
        compare(R.clock(0), "0:00");
        compare(R.clock(7999), "0:07");
        compare(R.clock(750000), "12:30");
        compare(R.clock(3723000), "1:02:03");
        compare(R.clock(-5), "0:00");
        compare(R.clock("x"), "0:00");
        compare(R.spoken(65000), "Recording the screen, 1:05. Stop recording");
    }
}
