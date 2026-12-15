"""Produce replay functions from the pinned contract crate's answers."""
from pathlib import Path


def literal(data):
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in data)+'"'


def decode(token):
    return bytes.fromhex(token) if token!='-' else b''


def emit(tests,name,call):
    tests.extend([f'pub fn test_cli_{name}() -> bool:', '\tfacets no_gc, fuel', '\treturn '+call, ''])


values = [Path('values_test.in').read_text()]
faces = [Path('faces_test.in').read_text()]
unpack = values[0].split('fn cli_test_value')[0].split('\n',1)[1]
faces.insert(1,unpack)
constants = {}
for i,line in enumerate(Path('faces.tsv').read_text().splitlines()):
    mode, raw, data, *fields = line.split('\t')
    if mode=='value':
        body, skipped = fields
        assert len(decode(raw))<=384*4
        emit(values, 'value_'+str(i), 'cli_test_value(raw: {}, buf: {}, full: {}, skipped: {})'.format(
            *(literal(decode(v)) for v in (raw,data,body,skipped))))
        continue
    idx = fields.pop(0)
    if mode=='type':
        face=payload=digest='-'
        expected,=fields
    else:
        face,payload,expected,digest=fields
    assert len(decode(raw))<=2048*4 and len(decode(face))<=384*4
    for v in [raw,data]:
        if v not in constants:
            constants[v]='CLI_FIXTURE_'+str(len(constants))
    call = ('cli_test_face(raw: {}, text: {}, index: {}, face: {}, data: {}, expected: {}, digest: {})'
        .format(constants[raw],constants[data],idx,literal(decode(face)),literal(decode(payload)),
                literal(decode(expected)),literal(b'' if digest=='-' else digest.encode())))
    emit(faces,'face_'+str(i),call)
faces.insert(2,'\n'.join('const '+name+': Slice[u8]='+literal(decode(data)) for data,name in constants.items()))
for module,lines in [('values',values),('faces',faces)]:
    Path(module+'_test.lsrk').write_text('\n'.join(lines)+'\n')
