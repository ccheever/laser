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
import re
NONE=0xffffffff
def refusal(text):
    # Parse a Debug Refusal into K's argument words and the texts K renders.
    m=re.fullmatch(r'Refusal \{ code: "E0(\d+)", arguments: \[(.*)\] \}',text)
    code,rest=m[1],m[2]
    entries,texts=[],['E0'+code]
    while rest:
        rest=rest.lstrip(', ')
        if not rest: break
        if rest.startswith('Text("'):
            end=rest.index('")')
            entries.append((1,0,0)); texts.append(rest[6:end]); rest=rest[end+2:]
        elif rest.startswith('Float('):
            end=rest.index(')')
            entries.append((2,int(rest[6:end]),0)); rest=rest[end+1:]
        elif rest.startswith('Unsigned('):
            end=rest.index(')')
            n=int(rest[9:end]); entries.append((3,n&NONE,n>>32)); rest=rest[end+1:]
        elif rest.startswith('Nested('):
            depth=0
            for j,ch in enumerate(rest):
                depth+=ch=='('; depth-=ch==')'
                if depth==0: break
            inner_words,inner_texts=refusal(rest[7:j])
            entries.append((4,len(inner_words),0)); entries.extend(inner_words)
            texts.append(inner_texts[0]); rest=rest[j+1:]
        else: raise ValueError(rest)
    return entries,texts
def typed(text):
    # Rust built for delivery raises a Refusal, or panics where no typed form exists.
    if not text.startswith('Refusal {'): return struct.pack('<I',NONE)
    entries,texts=refusal(text)
    data=struct.pack('<I',len(entries))+b''.join(struct.pack('<III',*e) for e in entries)
    return data+b''.join(message(t) for t in texts)
def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'
def main():
    errors=iter(Path('oracle/rect.errors').read_text().splitlines())
    deliveries=iter(Path('oracle/rect.typed').read_text().splitlines())
    data=b''
    for line in Path('oracle/rect.tsv').read_text().splitlines():
        row=words(line)
        data+=pack(row)
        if row[-1]!=0: data+=message(next(errors))+typed(next(deliveries))
    assert next(errors,None) is None and next(deliveries,None) is None
    print('pub fn test_cam_rect() -> bool:')
    print('\treturn cam_rect_vectors('+literal(data)+')')
    errors=iter(Path('oracle/rigs.errors').read_text().splitlines())
    deliveries=iter(Path('oracle/rigs.typed').read_text().splitlines())
    groups=Path('oracle/rigs.tsv').read_text().strip().split('\n\n')
    for i,g in enumerate(groups):
        data=b''
        for line in g.splitlines():
            row=words(line)
            data+=pack(row)
            if row[2]>=100: data+=message(next(errors))+typed(next(deliveries))
        print(f'pub fn test_cam_rigs_{i}() -> u32:')
        print('\treturn cam_replay('+literal(data)+')')
    assert next(errors,None) is None and next(deliveries,None) is None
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

if __name__=='__main__':
    main()
