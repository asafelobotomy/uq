// Stands in for the app's own object in the tests of components that read it. `screenshotDir` is
// set, so nothing is remembered in the person's files.
pragma Singleton
import QtQuick

QtObject {
    property string page: "test"
    property string pagesJson: "[]"
    property string highlight: ""
    property string screenshotDir: "/nowhere"
}
