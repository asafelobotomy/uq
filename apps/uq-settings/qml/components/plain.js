.pragma library

// Tooltips and dialog titles can't be told to show plain text: Qt would take a name that looks like
// HTML (a Wi-Fi network's, a Bluetooth device's) as HTML, and fetch a picture it names. A word
// joiner after each "<" stops that, and is not seen.
function plain(text) {
    return String(text === undefined || text === null ? "" : text).replace(/</g, "<\u2060");
}
