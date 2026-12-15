"""Assemble the standalone build and the mutation copies in the same order."""
import sys
from pathlib import Path

base = Path('vendor/base/006')
modules = """types codec index store number parse json plan shapes decode encode
declared native unicode diagnostic project tree transfer objects rows session
layout slab writer boundary oracle/access oracle/wire oracle/replay""".split()

def join():
    number = (base/'number.lsrk').read_text()
    first, body = number.split('\n', 1)
    assert first.startswith('from "fields.lsrk" import ')
    # The case conversion tables are independent of UTF-8 validation.
    text = (base/'text.lsrk').read_text().split('const BASE_PAIRS:', 1)[0]
    return ((base/'fields.lsrk').read_text() + body + text +
            ''.join(Path(name+'.lsrk').read_text() for name in modules))

if __name__ == '__main__':
    Path(sys.argv[1]).write_text(join())
