import re,os,json
from pathlib import Path

def fixtures(tree,out,run,flags,mode):
    original=(tree/'text/android/tests/shaper_parity.rs').read_text()
    names=re.findall(r'#\[test\]\nfn (\w+)',original)
    assert len(names)==5
    src=original.replace('//!','//').replace('#[test]','')
    src=src.replace('exact_text_android::decode_packed_run(', 'decode_packed_run(').replace('decode_packed_run(', 'super::wire(')
    src=src.replace('map.fill(text);','super::map(text); map.fill(text);')
    src=src.replace('AndroidShaper::new(', 'super::Probe::new(').replace('shaper.fonts.lang(lang_tag)','shaper.tag(lang_tag)')
    src=src.replace('decode_packed_run, monotone_clusters, AndroidShaper,','monotone_clusters,')
    src+='\npub fn all(){'+''.join(n+'();' for n in names)+'}\n'
    (out/'cases.rs').write_text(src)
    os.environ['CASES']=str(out/'cases.rs')
    run(*flags,Path('oracle/fixtures.rs').resolve(),'-o','fixtures')
    data=run(out/'fixtures')
    rows=data.splitlines()
    data=''.join(x+'\n' for x in rows if x.startswith(('[0,','[1,')))
    traces=''.join(x+'\n' for x in rows if x=='start' or x.startswith('[['))
    session=Path('oracle/sessions.txt')
    if mode=='harvest': (out/session.name).write_text(traces)
    assert session.read_text()==traces
    path=Path('oracle/fixtures.jsonl')
    if mode=='harvest': (out/path.name).write_text(data)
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

def streams():
    def pack(v): return b''.join(x.to_bytes(4,'little') for x in v)
    for group in Path('oracle/sessions.txt').read_text().split('start\n')[1:]:
        data=bytearray()
        for event in map(json.loads,group.splitlines()):
            v,t,k,r=event
            data+=pack(map(len,event))+pack(v)+bytes(t)+bytes(k)+pack(r)
        yield data

def sessions():
    src=Path('oracle/sessions.lsrk').read_text()
    for i,stream in enumerate(streams()):
        src+=f'\npub fn test_ta_session_{i}() -> u32:\n\treturn ta_trace({literal(stream)})\n'
    return src
