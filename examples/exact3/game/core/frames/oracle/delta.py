"""Harvest actual dependency edits and replay their operands, order and kind."""
import json
from pathlib import Path
import struct
from extra import literals

here=Path(__file__).resolve().parent


def harvest(game,run,mode):
    publish=(game/'core/src/present/publish.rs').read_text()
    diff=publish[publish.index('                if delta {'):publish.index('\n            }\n            self.report.removed')]
    remove='g.users.remove(self.scopes.epoch, &(*dep, run.scope.1));'
    insert='g.users\n                            .stage_insert(self.scopes.epoch, (*dep, run.scope.1), ());'
    assert diff.count(remove)==diff.count(insert)==1
    diff=diff.replace(remove,'edits.push(*dep);').replace(insert,'edits.push(*dep | 32768);')
    reads=(game/'core/src/tests/present_reads.rs').read_text()
    checks=reads[reads.index('        let mut rows ='):reads.index('\n    }\n}',reads.index('        let mut rows ='))]
    source=(here/'edits.rs').read_text().replace('ORIGINAL_DIFF',diff).replace('ORIGINAL_CHECKS',checks)
    Path('edits.rs').write_text(source)
    run(2,'rustc','--edition=2021','-O','-Coverflow-checks=yes','edits.rs')
    log=run(2,'./edits')
    if mode=='harvest': (here/'edits.txt').write_text(log)
    assert log and log==(here/'edits.txt').read_text()


def cases():
    body=[(here/'edits.lsrk').read_text()]
    for i,line in enumerate((here/'edits.txt').read_text().splitlines()):
        trim,*data=map(json.loads,line.split('|'))
        a,b,ops=[literals(b''.join(struct.pack('<H',x) for x in row)) for row in data]
        body += [f'pub fn test_gc_frames_delta_{i}() -> bool:',
                 f'\treturn gc_frames_test_delta(before: {a}, after: {b}, edits: {ops}, trim: {str(bool(trim)).lower()})']
    return '\n'.join(body)
