import struct
from pathlib import Path
def words(text):
    return [int(word) for word in text.split()]
def pack(ws):
    return b''.join(struct.pack('<I',w) for w in ws)
def message(text):
    # A refusal row is followed by the length and bytes of Rust's panic text.
    raw=text.encode()
    return struct.pack('<I',len(raw))+raw+b'\0'*(-len(raw)%4)
def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'
errors=iter(Path('oracle/rect.errors').read_text().splitlines())
data=b''
for line in Path('oracle/rect.tsv').read_text().splitlines():
    row=words(line)
    data+=pack(row)
    if row[-1]!=0: data+=message(next(errors))
assert next(errors,None) is None
print('pub fn test_cam_rect() -> bool:')
print('\treturn cam_rect_vectors('+literal(data)+')')
errors=iter(Path('oracle/rigs.errors').read_text().splitlines())
groups=Path('oracle/rigs.tsv').read_text().strip().split('\n\n')
for i,g in enumerate(groups):
    data=b''
    for line in g.splitlines():
        row=words(line)
        data+=pack(row)
        if row[2]>=100: data+=message(next(errors))
    print(f'pub fn test_cam_rigs_{i}() -> u32:')
    print('\treturn cam_replay('+literal(data)+')')
assert next(errors,None) is None
data=b''
for line in Path('oracle/text.tsv').read_text().splitlines():
    fields,text=line.split('\t')
    data+=pack(words(fields))+message(text)
print('pub fn test_cam_text() -> bool:')
print('\treturn cam_text_vectors('+literal(data)+')')
for line in Path('oracle/digest.tsv').read_text().splitlines():
    n,h=line.split()
    if int(n)<=2:
        print(f'pub fn test_cam_digest_{n}() -> bool:')
        print(f'\treturn cam_digest({n})==0x{h}')
