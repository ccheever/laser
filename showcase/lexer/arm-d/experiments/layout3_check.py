#!/usr/bin/env python3
"""Independent actual-word layout/CFG checks and optional Layout.check probe.

@ref LLP 0002.003#34-producers — verify every block, including cold blocks.
@ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checks are not proofs.
"""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import struct

import layout3 as task
from instrument import object_text

RAW, ROOT = task.RAW, task.ROOT


def signed(n, bits):
    return n-(1 << bits) if n & (1 << (bits-1)) else n


def decode(w, pc):
    # Only the control/PC-relative fields matter; ordinary words stay literal.
    if w & 0x7c000000 == 0x14000000:
        return ('bl' if w >> 31 else 'b', (), pc+4*signed(w & 0x3ffffff, 26))
    if w & 0xff000010 == 0x54000000:
        return ('cond', (w & 15,), pc+4*signed((w >> 5) & 0x7ffff, 19))
    if w & 0x7e000000 == 0x34000000:
        return ('cb', (w >> 31, (w >> 24) & 1, w & 31),
                pc+4*signed((w >> 5) & 0x7ffff, 19))
    if w & 0x7e000000 == 0x36000000:
        return ('tb', ((w >> 24) & 1, w & 31, ((w >> 26) & 32) | ((w >> 19) & 31)),
                pc+4*signed((w >> 5) & 0x3fff, 14))
    if w & 0x9f000000 == 0x10000000:
        return ('adr', (w & 31,), pc+signed(((w >> 29) & 3) | (((w >> 5) & 0x7ffff) << 2), 21))
    if w & 0x3b000000 == 0x18000000:
        return ('literal', (w & 0xff00001f,), pc+4*signed((w >> 5) & 0x7ffff, 19))
    if w & 0xfffffc1f == 0xd65f0000:
        return ('ret', ((w >> 5) & 31,), None)
    assert w & 0x9f000000 != 0x90000000, 'unexpected ADRP'
    assert w & 0xfe000000 != 0xd6000000, 'unexpected indirect control'
    return ('ordinary', (w,), None)


def literal(path):
    text = path.read_text()
    header, body = text.split('\nwords\n')
    meta = {}
    for line in header.splitlines()[1:]:
        key, *rest = line.split()
        if key == 'pool':
            meta.setdefault('pools', []).append((rest[0], int(rest[1]), int(rest[2])))
        elif key == 'codeBitmap':
            meta[key] = [bool(int(x)) for x in rest]
        else:
            meta[key] = int(rest[0])
    return meta, [int(x, 0) for x in body.split()]


HANDOFF = task.HERE.parent / 'image/dscan-layout-unproved'


def entry_maps(c):
    # The old entry block must lead the new image at the declared new entry (review fix: Sol and Grok, Medium).
    starts = {b['oldStart']: b['newStart'] for b in c['blocks']}
    return starts.get(c['oldEntry']) == c['newEntry']


def artifact():
    c = task.read('block-map.json')
    # The tracked hand-off must be the checked, timed payload byte for byte (review fix: Sol and Grok, Low).
    assert (HANDOFF / 'block-map.json').read_bytes() == (RAW / 'block-map.json').read_bytes()
    assert (HANDOFF / 'lexer-image.words').read_bytes() == (RAW / 'dscan-layout.words').read_bytes()
    assert entry_maps(c), 'old entry block is not at the new entry'
    moved = json.loads(json.dumps(c))
    first = next(b for b in moved['blocks'] if b['oldStart'] == c['oldEntry'])
    first['newStart'] += 4
    assert not entry_maps(moved), 'entry regression: a relocated entry block must be rejected'
    om, old = literal(task.IMAGE / 'lexer-image.words')
    nm, new = literal(RAW / 'dscan-layout.words')
    old_bytes, new_bytes = task.pack(old), task.pack(new)
    assert hashlib.sha256(old_bytes).hexdigest() == c['oldSha256'] == task.PIN
    assert hashlib.sha256(new_bytes).hexdigest() == c['newSha256']
    assert new_bytes == object_text(RAW / 'dscan-layout.o') == (RAW / 'dscan-layout.bin').read_bytes()
    blocks, order, positions = c['blocks'], c['order'], c['positions']
    assert sorted(order) == list(range(len(blocks)))
    assert all(order[positions[i]] == i and positions[order[i]] == i for i in order)
    assert c['oldCodeWords'] == om['codeWords'] and c['newCodeWords'] == nm['codeWords']
    assert c['oldEntry'] == c['newEntry'] == om['entryOffset']//4 == nm['entryOffset']//4 == 0
    assert om['frameBytes'] == nm['frameBytes'] == 25904 and om['frameAlign'] == nm['frameAlign'] == 16
    assert om['codeBitmap'] == [True]*om['codeWords'] + [False]*(len(old)-om['codeWords'])
    assert nm['codeBitmap'] == [True]*nm['codeWords'] + [False]*(len(new)-nm['codeWords'])
    assert old_bytes[4*c['oldCodeWords']:] == new_bytes[4*c['newCodeWords']:]
    delta = 4*(c['newCodeWords']-c['oldCodeWords'])
    assert [(n, p+delta, size) for n, p, size in om['pools']] == nm['pools']
    old_cursor = new_cursor = 0
    extent = lambda b: b['words'] + (1 if b['edit'] == 'insertJump' else
                                    -1 if b['edit'] == 'deleteJump' else 0)
    for i, b in enumerate(blocks):
        assert b['id'] == i and b['words'] > 0 and b['oldStart'] == old_cursor
        old_cursor += b['words']
    for i in order:
        assert blocks[i]['newStart'] == new_cursor
        new_cursor += extent(blocks[i])
    assert old_cursor == c['oldCodeWords'] and new_cursor == c['newCodeWords']
    starts = {4*b['oldStart']: 4*b['newStart'] for b in blocks}

    def relocate(t):
        if t < 4*c['oldCodeWords']:
            assert t in starts, ('not a block leader', t)
            return starts[t]
        assert t < len(old_bytes)
        return t+delta

    adr_rows, counts = [], Counter()
    old_nonbranch, new_nonbranch = Counter(), Counter()

    def retained(ow, nw):
        a, b = decode(old[ow], 4*ow), decode(new[nw], 4*nw)
        assert a[:2] == b[:2], (ow, nw, a, b)
        if a[0] in ['adr', 'literal']:
            assert a[2] >= 4*c['oldCodeWords'] and b[2] == relocate(a[2])
            adr_rows.append(dict(oldWord=ow, newWord=nw, oldTarget=a[2], newTarget=b[2], kind=a[0]))
            key = (a[0], a[1], a[2]-4*c['oldCodeWords'])
            old_nonbranch[key] += 1
            new_nonbranch[(b[0], b[1], b[2]-4*c['newCodeWords'])] += 1
        elif a[2] is not None:
            assert b[2] == relocate(a[2]), (ow, nw, a, b)
        elif a[0] == 'ordinary':
            assert old[ow] == new[nw]
            old_nonbranch[old[ow]] += 1
            new_nonbranch[new[nw]] += 1
        else:
            assert a[0] == 'ret' and a[1] == (30,)
        return a[0]

    for block in blocks:
        o, n, size, edit = (block[k] for k in ['oldStart', 'newStart', 'words', 'edit'])
        counts[edit] += 1
        for j in range(size-1):
            assert retained(o+j, n+j) in ['ordinary', 'adr', 'literal']
        ot, nt = o+size-1, n+size-1
        a = decode(old[ot], 4*ot)
        if edit == 'deleteJump':
            assert a[0] == 'b' and relocate(a[2]) == 4*nt
        elif edit == 'complement':
            b = decode(new[nt], 4*nt)
            assert a[0] == b[0] and a[0] in ['cond', 'cb', 'tb']
            if a[0] == 'cond':
                assert a[1][0] < 14 and b[1] == (a[1][0] ^ 1,)
            elif a[0] == 'cb':
                assert b[1] == (a[1][0], a[1][1] ^ 1, a[1][2])
            else:
                assert b[1] == (a[1][0] ^ 1, a[1][1], a[1][2])
            assert relocate(a[2]) == 4*(nt+1) and relocate(4*(ot+1)) == b[2]
        elif edit == 'insertJump':
            assert retained(ot, nt) not in ['b', 'ret']
            b = decode(new[nt+1], 4*(nt+1))
            assert b[0] == 'b' and b[2] == relocate(4*(ot+1))
        else:
            assert edit == 'unchanged'
            retained(ot, nt)
            if a[0] not in ['b', 'ret']:
                assert relocate(4*(ot+1)) == 4*(nt+1)
    assert old_nonbranch == new_nonbranch
    accounting = task.read('layout-accounting.json')
    if task.V2:
        holes = set(task.read('undecodable.json')['words'])
        for b in blocks:
            if holes.intersection(range(b['oldStart'], b['oldStart']+b['words'])):
                assert b['edit'] == 'unchanged'
                assert positions[b['id']]+1 == positions[b['id']+1]
    assert counts['deleteJump'] == accounting['removedStaticBranches']
    assert counts['insertJump'] == accounting['addedStaticBranches']
    assert counts['complement'] == accounting['invertedStaticBranches']
    linked = []
    for name in ['dscan', 'dscan-layout']:
        data = (RAW / (name + '.bin')).read_bytes()
        binary = (RAW / 'bin' / name).read_bytes()
        assert binary.count(data) == 1
        # The adapter separately checks symbol/section extent and loaded bytes.
        info = (RAW / ('image-info-' + name + '.log')).read_text()
        assert json.loads(info.splitlines()[-1])['image_sha256'] == hashlib.sha256(data).hexdigest()
        linked.append(name)
    result = dict(checkedBlocks=len(blocks), edits=dict(counts), oldWords=len(old), newWords=len(new),
           oldCodeWords=c['oldCodeWords'], newCodeWords=c['newCodeWords'],
           suffixBytes=len(old_bytes)-4*c['oldCodeWords'], suffixIdentical=True,
           nonBranchInstructions=sum(old_nonbranch.values()), nonBranchMultisetIdentical=True,
           pcRelativeData=adr_rows, ordinaryWordsExact=True, callsReturnsAndEdgesChecked=True,
           linkedImages=linked, imageOccurrencesEach=1,
           oldSha256=c['oldSha256'], newSha256=c['newSha256'])
    task.save('artifact-checks.json', result)
    print(json.dumps(result, indent=2))


def array(name, values):
    lines = [f'def {name} : Array (BitVec 32) := #[']
    lines += ['  ' + ', '.join(f'0x{x:08x}' for x in values[i:i+16]) + ','
              for i in range(0, len(values), 16)]
    return '\n'.join(lines) + '\n]\n'


def structural():
    # A single Lean process evaluates this checkout's checker source, with only
    # matching, warm Arm64 dependencies borrowed read-only from the main tree.
    package = ROOT / 'validator-layout'
    warm_lib = task.WARM / 'validator/.lake/build/lib/lean'
    assert (warm_lib / 'Validator/Arm64/Exec.olean').is_file()
    own_sources = sorted((ROOT / 'validator/Validator/Arm64').rglob('*.lean'))
    assert all(p.read_bytes() == (task.WARM / p.relative_to(ROOT)).read_bytes() for p in own_sources)
    c = task.read('block-map.json')
    _, old = literal(task.IMAGE / 'lexer-image.words')
    _, new = literal(RAW / 'dscan-layout.words')
    certificate = (package / 'Layout/Certificate.lean').read_text()
    checker = (package / 'Layout/Checker.lean').read_text()
    source = certificate + '\n' + checker.replace('import Layout.Certificate\n', '')
    source += '\nnamespace Layout.DscanProbe\nset_option maxRecDepth 1000000\nset_option maxHeartbeats 0\n'
    source += array('oldWords', old) + array('newWords', new)
    source += 'def cert : Layout.Certificate := {\n'
    for k in ['oldCodeWords', 'newCodeWords', 'oldEntry', 'newEntry']:
        source += f'  {k} := {c[k]}\n'
    source += '  blocks := #[\n'
    rows = [f'⟨{b["oldStart"]}, {b["words"]}, {b["newStart"]}, .{b["edit"]}⟩' for b in c['blocks']]
    source += '\n'.join('    ' + ', '.join(rows[i:i+8]) + ',' for i in range(0, len(rows), 8))
    source += '\n  ], order := #[' + ', '.join(map(str, c['order'])) + ']\n'
    source += '  positions := #[' + ', '.join(map(str, c['positions'])) + '] }\n'
    source += '#eval (partitions cert, check oldWords newWords cert)\n'
    source += '#eval cert.blocks.toList.zipIdx.filterMap fun (b,i) => if block cert oldWords newWords b then none else some i\n'
    source += '#eval (List.range oldWords.size).filterMap fun i => if i < cert.oldCodeWords && (Validator.Arm64.decode oldWords[i]!).isNone then some i else none\n'
    source += 'end Layout.DscanProbe\n'
    assert len(source.splitlines()) <= 1500
    probe = RAW / 'Check.lean'
    assert not probe.exists()
    probe.write_text(source)
    try:
        text = task.run(['python3', Path.home() / 'projects/laser-lanes/_orch/lean-guard.py',
                  RAW / 'structural-output.log', 'lean', '-M', '28000', '-j', '1', probe],
                 'structural-guard', cwd=package,
                 extra={'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1', 'LEAN_GUARD_GB': '30',
                        'LEAN_PATH': str(warm_lib)})
        print(text)
    finally:
        probe.rename(RAW / 'Check.source.txt')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action', choices=['artifact', 'structural'])
    version = parser.add_mutually_exclusive_group()
    version.add_argument('--v1', action='store_true', help='check the archived v1 handoff')
    version.add_argument('--v2', action='store_true', help='check the current v2 handoff (default)')
    args = parser.parse_args()
    if not args.v1:
        task.V2, task.RAW = True, task.RAW / 'v2'
        RAW = task.RAW
    else:
        HANDOFF = HANDOFF / 'v1'
    globals()[args.action]()
