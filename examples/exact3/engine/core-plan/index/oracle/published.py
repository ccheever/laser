"""Join host entry points after the existing portable index fragments."""
from pathlib import Path
from schema import imported_owner
from sources import body as portable, inline


def body(narrow=False):
    return portable(narrow) + inline('index/host/geometry.lsrk')


def owner():
    return imported_owner(body()) + Path('index/owner.lsrk').read_text()
