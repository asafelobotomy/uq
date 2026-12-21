"""The pictures on uQ's ROM file types: each one drawn to look like the thing the game came on.

`draw(slug, label)` gives the SVG for one platform. Every icon has the same three layers, in this
order, so that a file manager can put a game's cover where the sticker is (uQportal does):

    the shell            the cartridge, card or disc itself
    <g id="art">         the sticker or printed side. Nothing else is in it, so its painted shape
                         is exactly where a cover goes
    <g id="sticker">     what the plain icon prints on the sticker: colour bands and the name.
                         A cover hides it
    <g id="over">        what lies on top of a sticker or cover: a disc's hub, the light on it

Shapes are drawn here from the real things' proportions; no maker's logo or lettering is used.
"""
from . import atari, computers, discs, nintendo, others, sega
from .base import render

DRAWINGS = {}
for _module in (nintendo, sega, atari, others, computers, discs):
    DRAWINGS.update(_module.DRAWINGS)


def draw(slug, label):
    return render(DRAWINGS[slug](), label)
