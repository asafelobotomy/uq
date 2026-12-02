# A Qt 6 drop target for scripts/electron-dnd-live.sh: prints "QTDROP <what>" for each enter and drop.
import sys
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QApplication, QLabel


class Target(QLabel):
    def __init__(self):
        super().__init__("drop here")
        self.setAcceptDrops(True)
        self.setAlignment(Qt.AlignmentFlag.AlignCenter)
        self.setWindowTitle("dnd-qt")
        self.resize(600, 500)

    def dragEnterEvent(self, e):
        print("QTDROP enter " + " ".join(e.mimeData().formats()), flush=True)
        e.acceptProposedAction()

    def dragMoveEvent(self, e):
        e.acceptProposedAction()

    def dropEvent(self, e):
        md = e.mimeData()
        for f in md.formats():
            d = bytes(md.data(f))
            print(f"QTDROP data {f} len={len(d)} {d[:100]!r}", flush=True)
        urls = [u.toLocalFile() or u.toString() for u in e.mimeData().urls()]
        print("QTDROP files " + " ".join(urls) if urls else "QTDROP text " + e.mimeData().text(), flush=True)
        e.acceptProposedAction()


app = QApplication(sys.argv)
w = Target()
w.show()
print("QTDROP ready", flush=True)
sys.exit(app.exec())
