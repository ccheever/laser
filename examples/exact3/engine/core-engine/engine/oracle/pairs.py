"""Check the real engine row-pair callback against scene's K provider."""
import os
import json
from pathlib import Path
import struct
from stack import driver, boolean
from sides import literal


def capture(c, adapted=False):
    code = (c.rust / 'scene/src/row_pairs_tests.rs').read_text()
    builders = code[code.index('fn node_item('):code.index('/// Two-column')]
    builders += code[code.index('fn list_scene('):code.index('#[test]')]
    fixture = Path('engine/oracle/pairs.rs').read_text().replace('// SCENE_BUILDERS', builders)
    body = Path('oracle/adapter/pairs.rs').read_text()
    fixture = fixture.replace('// PACK', body.split('// END_PACKET')[0])
    flags = []
    if adapted:
        os.environ['CE_BINDINGS'] = str(c.abi / 'lifecycle.rs')
        flags = ['-L', c.abi, '-lstatic=lifecycle']
        lib = (c.rust / 'engine/core-engine/src/lib.rs').read_text()
        start = lib.index('pub fn collect_core_row_pairs(')
        stop = lib.index('    let Some(rows) = held_rows else {', start)
        fixture += '\nmod ce_bindings { include!(env!("CE_BINDINGS")); }\n'
        fixture += lib[start:stop] + body + '}\n'
        fixture = fixture.replace('// ADAPTED', '''assert_eq!(expected, collect_core_row_pairs(
            held, published, &numbers, list_parents, rev));''')
    source = c.scratch / ('ce_pairs_k.rs' if adapted else 'ce_pairs.rs')
    source.write_text(fixture)
    return driver(c, source, flags)


def tests():
    rows = [json.loads(row) for row in Path('engine/oracle/pairs.jsonl').read_text().splitlines()]
    assert len(rows) == 36 and any(row[-1] for row in rows)
    tests = Path('engine/oracle/pairs_test.lsrk').read_text()
    def loan(words):
        return literal(struct.pack('<' + 'I'*len(words), *words))
    for i, (mode, images, packet, replies, pairs) in enumerate(rows):
        if i % 6 == 0:
            tests += f'\n@export_abi\nfn test_ce_pairs_{i}() -> bool:\n\tfacets fuel\n'
        assert len(packet) <= 256 and len(replies) <= 32 and len(pairs) <= 8
        tests += (f'\tif not ce_pair_trace(indexed:{boolean(bool(mode))},images:{boolean(images)},'
                  f'packet:{loan(packet)},answers:{loan(replies)},expected:{loan(pairs)}): return false\n')
        if i % 6 == 5:
            tests += '\treturn true\n'
    return tests


def mutations():
    return [
        ('skip slot', 'if phase==1 and found:', 'if phase==1 and not found:'),
        ('reply capacity', 'if replies.len-n<2:', 'if replies.len-n<=2:'),
        ('position overflow', 'if position>=4294967295:', 'if position>4294967295:'),
        ('stale phase', 'or phase>2: return -3', 'or phase>3: return -3'),
        ('missing parent', 'if old==0 or old==4294967295 or data[old]!=id:', 'if old==0 or old==4294967295 or data[old]==id:'),
        ('same generation', 'data[at+1]==data[row+1]', 'data[at+1]!=data[row+1]'),
        ('candidate role', 'data[row+4]!=role', 'data[row+4]==role'),
        ('incoming row', 'pairs[work.count*2]=data[new]', 'pairs[work.count*2]=data[old]'),
        ('departing row', 'pairs[work.count*2+1]=data[old]', 'pairs[work.count*2+1]=data[new]'),
        ('requested row', 'work.request=id', 'work.request=id+1'),
    ]
