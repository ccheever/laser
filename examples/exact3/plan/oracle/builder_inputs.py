"""Observe selected builder calls without changing the original decoder streams."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re

tools = Path(__file__).parent
names = ('str','primitive','list','list_with_maximum','option','record','string_enum',
         'code','constant','query_param','theme_entry','theme_token')

def instrument(text):
    pattern = r'\b(b|builder|resumed)\s*\.\s*('+'|'.join(names)+r')\('
    traced, edits = re.subn(pattern, r'\1.trace_\2(', text)
    assert edits
    return traced+'\nuse builder_inputs::Probe;\n'+(tools/'builder_inputs.rs').read_text()

def rows(data):
    pos = 0
    def take(size):
        nonlocal pos
        start = pos
        pos += size
        assert pos<=len(data)
        return data[start:pos]
    def word():
        return int.from_bytes(take(4),'little')
    def blob():
        return take(word())
    while pos<len(data):
        name = names[take(1)[0]]
        args = blob()
        index, length = word(), word()
        before, after = blob(), blob()
        assert len(before)>=28 and before[:28]==after[:28]
        if name=='code':
            assert len(args)==length>0
        elif name=='constant':
            assert length and args
        else:
            assert length==0
        if name in ('list','option','list_with_maximum'):
            assert len(args)==(8 if name=='list_with_maximum' else 4)
        if name=='primitive':
            assert len(args)==1 and args[0]<4
        if name=='query_param':
            assert index==0
        yield name, before==after

def report(out, fixtures):
    expected = json.loads((tools/'fixture_hashes.json').read_text())['fixtures']
    counts, unchanged = Counter(), Counter()
    sha = hashlib.sha256()
    files = 0
    for group,receipt in sorted(fixtures.items()):
        assert receipt==expected[group], group
        cases = sorted((out/group).glob('*.builder'))
        assert len(cases)==receipt['tests']
        for case in cases:
            data = case.read_bytes()
            sha.update(str(case.relative_to(out)).encode()+b'\0'+len(data).to_bytes(8,'little')+data)
            files += bool(data)
            for op,same in rows(data):
                counts[op]+=1
                if same:
                    unchanged[op]+=1
    assert set(counts)==set(names)
    assert unchanged['primitive'] and unchanged['record'] and unchanged['list_with_maximum']
    result = dict(operations=counts,unchanged=unchanged,tests_with_calls=files,sha256=sha.hexdigest())
    (out/'builder.json').write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
    assert result==json.loads((tools/'builder_hashes.json').read_text()),result
    print(result,flush=True)
