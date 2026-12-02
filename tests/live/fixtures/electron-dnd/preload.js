const { contextBridge, ipcRenderer } = require("electron");
contextBridge.exposeInMainWorld("dnd", {
    drag: () => ipcRenderer.send("drag"),
    log: (m) => ipcRenderer.send("log", m),
    file: process.env.DND_FILE,
});
