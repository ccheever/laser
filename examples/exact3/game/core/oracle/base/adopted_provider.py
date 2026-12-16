"""Use the Saves adoption protocol and exact comparison helpers."""
from pathlib import Path
import re
import sys


def source(core):
    text = (core/'vendor/game/data/text.lsrk').read_text()
    for path, name in [('routes', 'same'), ('plan', 'name')]:
        file = (core/'saves'/(path+'.lsrk')).read_text()
        body, = re.findall(r'^fn gc_saves_'+name+r'\(.*\n(?:\t.*\n)+', file.replace('pub fn ', 'fn '), re.M)
        text += body
    return text + (core/'saves/adopt.lsrk').read_text().replace('record GcSavesAdoption:', 'pub record GcSavesAdoption:')


if __name__ == '__main__':
    Path('adopted_ops.lsrk').write_text(source(Path(sys.argv[1])))
