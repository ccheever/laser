import re,os,json
from pathlib import Path

def fixtures(tree,out,run,flags,mode):
    original=(tree/'text/android/tests/shaper_parity.rs').read_text()
    names=re.findall(r'#\[test\]\nfn (\w+)',original)
    assert len(names)==5
    src=original.replace('//!','//').replace('#[test]','')
    src=src.replace('exact_text_android::decode_packed_run(', 'decode_packed_run(').replace('decode_packed_run(', 'super::wire(')
    src=src.replace('map.fill(text);','super::map(text); map.fill(text);')
    src+='\npub fn all(){'+''.join(n+'();' for n in names)+'}\n'
    (out/'cases.rs').write_text(src)
    os.environ['CASES']=str(out/'cases.rs')
    run(*flags,Path('oracle/fixtures.rs').resolve(),'-o','fixtures')
    data=run(out/'fixtures')
    path=Path('oracle/fixtures.jsonl')
    if mode=='harvest': path.write_text(data)
    assert path.read_text()==data
    return names

def literal(v):
    return 'b"'+''.join('\\x%02x'%b for b in v)+'"'
def words(v):
    return literal(b''.join(x.to_bytes(4,'little') for x in v))

def replay():
    src=Path('oracle/replay.lsrk').read_text()
    for i,row in enumerate(Path('oracle/fixtures.jsonl').read_text().splitlines()):
        op,n,data,expected=json.loads(row)
        src+=f'\npub fn test_ta_fixture_{i}() -> bool:\n'
        if op==1:
            src+=f'\treturn ta_check_map(text: {literal(data)}, expected: {words(expected)})\n'
        elif n>1024:
            src+=f'\tvar raw: FixedArray[u8, {n}]=fixed_new()\n'
            for j,b in enumerate(data):
                if b: src+=f'\traw[{j}]={b}\n'
            src+=f'\treturn ta_check_wire(wire: raw.as_slice(), expected: {words(expected)})\n'
        else:
            src+=f'\treturn ta_check_wire(wire: {literal(data+[0]*(n-len(data)))}, expected: {words(expected)})\n'
    return src
