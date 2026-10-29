#!/usr/bin/env python3
"""Propose coordinates, CFG blocks and register-demand sets for tuned.bin.

@ref LLP 0002.003#34-producers — all proposals are rechecked on typed words.
"""
import hashlib
import importlib.util
import json
from pathlib import Path


def main():
    package = Path(__file__).resolve().parent
    spec = importlib.util.spec_from_file_location('tune_screen', package / 'screen.py')
    screen = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(screen)
    common = screen.configure()
    raw = screen.RAW
    m, source, fs = common.load('clean')
    position = common.metadata('tuned-map')
    target = {4*r['index']: r['target'] for r in position['rows']}
    assert all(source[4*r['index']] == r['source'] for r in position['rows'])
    assert len(source) == 6027
    source_live, source_next = common.optimize.liveness(source)
    target_live, target_next = common.optimize.liveness(target)
    rows = []
    for pc in source:
        rows.append(dict(index=pc//4,point=position['points'][pc//4],kept=position['widths'][pc//4],
            sourceUses=sorted(common.optimize.effects(source[pc])[0]),
            sourceDefs=sorted(common.optimize.effects(source[pc])[1]),
            targetUses=sorted(common.optimize.effects(target[pc])[0]),
            targetDefs=sorted(common.optimize.effects(target[pc])[1]),
            sourceLive=sorted(source_live[pc]),targetLive=sorted(target_live[pc]),
            sourceNext=[q//4 for q in source_next[pc]],targetNext=[q//4 for q in target_next[pc]]))
    from flag_proposal import propose
    extents = common.image.blocks(source,fs)
    flags = propose(source,target,extents,common)
    blocks = [dict(start=a//4,stop=b//4,**flag) for (a,b),flag in zip(extents,flags)]
    assert blocks[0]['start'] == 0 and blocks[-1]['stop'] == 6027
    for i,b in enumerate(blocks[:-1]):
        assert b['stop'] == blocks[i+1]['start']
    value = dict(sourceSha256=common.digest(raw / 'clean.bin'),
        targetSha256=common.digest(raw / 'tuned.bin'),rows=rows,
        points=position['points'],widths=position['widths'],blocks=blocks,
        functions=[dict(name=f['name'],start=f['start']//4,stop=f['end']//4) for f in fs])
    common.write('certificate.json',value)
    print('certificate:',len(rows),'sites;',len(blocks),'source blocks;',
        hashlib.sha256((raw / 'certificate.json').read_bytes()).hexdigest())


if __name__ == '__main__':
    main()
