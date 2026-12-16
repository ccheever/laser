from pathlib import Path
import json
import shutil
from replay import lit
from sweep import fragment
from vectors_verify import cases, word, field


def prefix(w, common):
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(f,w)
    hdr = ('from "json.lsrk" import base_unquote\nfrom "text.lsrk" import base_compare\n'
           'from "number.lsrk" import base_float\n')
    return (hdr + common + Path('release/oracle/session_capacity.lsrk').read_text() + Path('manual/grammar.lsrk').read_text()+'\n' +
            fragment('manual/spec.lsrk','xcli_elem') + fragment('parse/tokens.lsrk','xcli_p_equal') +
            Path('release/verify.lsrk').read_text().split('@export_abi')[0])


def fixture(doc):
    # The fixture lends an offset table in place of serde Value indexing.
    data=bytearray(8)
    def string(value):
        index=len(data)
        data.extend(field(value if type(value)==str else ''))
        return word(index)
    def array(items):
        index=len(data)
        data.extend(word(len(items))+b''.join(items))
        return word(index)
    def items(value):
        return value if type(value)==list else []
    def get(value,key):
        return value.get(key) if type(value)==dict else None
    for i,key in enumerate(('claims','properties')):
        offsets=[]
        for claim in items(get(doc,key)):
            inputs=items(get(get(claim,'counterexample'),'inputs'))
            row=string(get(claim,'verdict'))+string(get(claim,'fact'))+array([string(x) for x in inputs])
            offsets.append(word(len(data)))
            data.extend(row)
        data[4*i:4*i+4]=array(offsets)
    return bytes(data)


def replay(oracle):
    tests=[(oracle/'session_private.lsrk').read_text()]
    for i,(kind,s,expected) in enumerate(cases(oracle)):
        if kind=='replays':
            loan=lit(fixture(json.loads(s)))
            tests.append(f'pub fn test_xcli_session_{i}() -> bool:\n\tfacets fuel\n\treturn xcli_session_trial(data: {loan},expected: {lit(bytes(expected))})')
    return '\n'.join(tests)+'\n'
