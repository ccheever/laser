#!/usr/bin/env python3
"""Clean copies and dead recipes after unverified register promotion.

@ref LLP 0002.003#115-for-ccheever — keep prototypes outside the proved compiler.
"""
import json

import image
import instrument
import optimize


def build():
    m, code, fs = instrument.load_generated('promote-cache')
    before = dict(code)
    for _ in range(12):
        changes = optimize.forward(code, fs)+optimize.dead(code)+optimize.branch_layout(code)
        if not changes:
            break
    changes = {pc: ([text] if text else []) for pc, text in code.items() if text != before[pc]}
    print(image.emit(m, before, fs, 'postopt', changes))
    (image.RAW / 'postopt-static.json').write_text(json.dumps(dict(words_before=len(before),
        words_after=sum(bool(t) for t in code.values())), indent=2)+'\n')


if __name__ == '__main__':
    build()
