#!/usr/bin/env python3
"""Bind the measured normal/counter executables and source/certificate inputs.

@ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact-byte handoff to the orchestrator.
"""
import hashlib
import json
from pathlib import Path


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    package = Path(__file__).resolve().parent
    raw = package / 'raw/tune'
    names = ['arm-c','clean',*json.loads((raw/'candidates.json').read_text())[1:],
             'tuned','final-state','parity-ranges']
    names = list(dict.fromkeys(names))
    checked = json.loads((raw/'checked.json').read_text())
    files = []
    for name in names:
        for suffix in ('','-count'):
            binary = raw/'bins'/(name+suffix)
            assert checked[name+suffix] == digest(binary), name+suffix
            files.append(binary)
    files.extend(raw/p for p in ['clean.bin','tuned.bin','certificate.json','tuned-map.json',
        'tuned-image.json','tuned-linked.json','tuned-count-linked.json',
        'safe-1.jsonl','safe-2.jsonl','safe-results.json'])
    (raw/'SHA256SUMS').write_text(''.join(digest(p)+'  '+str(p.relative_to(raw))+'\n' for p in files))
    binaries = [p for p in files if p.parent.name == 'bins']
    (raw/'bins/SHA256SUMS').write_text(''.join(digest(p)+'  '+p.name+'\n' for p in binaries))
    commands = ['#!/bin/sh','set -eu',
        'bundle=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)',
        '(cd "$bundle" && shasum -a 256 -c SHA256SUMS)',
        'cd "$bundle/../../.."']
    for session in (1,2):
        order = names if session == 1 else names[::-1]
        commands.append('node showcase/lexer/bench/run.mjs '+
            ' '.join('"$bundle/bins/'+n+'"' for n in order)+
            ' --input showcase/lexer/bench/raw/dev-accepted.cat --rounds 9 --iters 50 --warmup 5'+
            f' --out "$bundle/studio-a-{session}.jsonl"')
    rerun = raw/'rerun-interleaved.sh'
    rerun.write_text('\n'.join(commands)+'\n')
    rerun.chmod(0o755)
    print(len(binaries),'normal/counter binary hashes;',len(files),'bundle hashes')


if __name__ == '__main__':
    main()
