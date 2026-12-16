"""Project the same session issuer, anchor store and lookup as Views."""
from pathlib import Path
import sys


def source(core):
    text = (core/'views/view.lsrk').read_text()
    store = text[text.index('record GcViewsIssuer:'):text.index('fn gc_view_with_anchor(')]
    find = text[text.index('fn gc_views_match('):text.index('fn gc_view_tick_anchor(')]
    return ('from "data_shape.lsrk" import gd_utf8\n\npub ' + store + find).replace('@export_abi\n', '')


if __name__ == '__main__':
    Path('anchorkey_ops.lsrk').write_text(source(Path(sys.argv[1])))
