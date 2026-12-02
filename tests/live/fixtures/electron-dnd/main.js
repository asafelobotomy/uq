// A stand-in Electron app for scripts/electron-dnd-live.sh: three drag sources and a click pad.
// Everything it sees is printed as "DND <event>" lines on stdout.
const { app, BrowserWindow, ipcMain, nativeImage } = require("electron");
const path = require("path");

const ICON = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAAAGklEQVR4nGMwnvn/PyWYYdSAUQNGDRguBgAAQ/fKHyPsfGAAAAAASUVORK5CYII=";
const file = process.env.DND_FILE;

app.whenReady().then(() => {
    const win = new BrowserWindow({
        title: "dnd-src",
        width: 600,
        height: 500,
        webPreferences: { preload: path.join(__dirname, "preload.js") },
    });
    win.loadFile(path.join(__dirname, "index.html"));
    win.on("page-title-updated", (e) => e.preventDefault());
    ipcMain.on("drag", (e) => {
        console.log("DND startDrag " + file);
        e.sender.startDrag({ file, icon: nativeImage.createFromDataURL(ICON) });
    });
    ipcMain.on("log", (_e, m) => console.log("DND " + m));
    console.log("DND ready ozone=" + (app.commandLine.getSwitchValue("ozone-platform") || "default") +
        " electron=" + process.versions.electron);
});
app.on("window-all-closed", () => app.quit());
