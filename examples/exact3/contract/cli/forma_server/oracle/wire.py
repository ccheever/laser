"""Compare the Rust private reader over bounded buffers with K line state."""
import random,shutil,struct
import group_runner as g

def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'

def generate():
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    start=src.index('fn read_line(')
    end=src.index('/// An inverse',start)
    (w/'wire.rs').write_text('use sha2::{Digest,Sha256};\n'+src[start:end])
    shutil.copyfile(g.oracle/'framing.rs',w/'framing.rs')
    g.rustc('framing','framing-ref',deps=('sha2',))
    rng=random.Random(22241)
    rows=[(d,n,c) for d,n in [(b'',0),(b'\n\n',0),(b'\xff\xfe\n',2),(b'\n \n\t \r',3),
        (b'1234\nx\n12345\ny',4),(b'abcd',4),(b'abcde',4),(b'abcde\n\nq\nr',0),
        (b' {}\r\n\t\xc0\n',8),(' \u3000\u00a0\n\u200b'.encode(),8),('a🎨\n'.encode(),5),
        (b'\xe0\xa0\n',3),(b'bad\xff\nmore\n',8)] for c in (1,3,8)]
    for i in range(70):
        d=bytearray(rng.randbytes(rng.choice([55,56,63,64,65,112,128,154])))
        for j in range(i%8):d[rng.randrange(len(d))]=10
        rows.append((bytes(d),rng.randrange(140),rng.randrange(1,63)))
    (w/'lines.bin').write_bytes(b''.join(struct.pack('<IBB',len(d),width,n)+d for d,n,width in rows))
    lines=g.run(2,'reference_wire',['./framing-ref']).splitlines()
    tags={'blank':2,'invalid':3,'long':4,'body':5}
    body=(g.oracle/'wire.in').read_text()
    for i,((d,n,width),line) in enumerate(zip(rows,lines,strict=True)):
        sha,*tokens=line.split()
        expected=bytearray()
        for token in tokens:
            tag,_,b=token.partition('/')
            value=bytes.fromhex(b)
            expected.extend(bytes([tags[tag],len(value)])+value)
        body+=f'\npub fn test_cli_wire_{i}() -> bool:\n\tfacets no_gc, fuel\n'
        body+=f'\treturn cli_wire_check(s: {literal(d)},want: {literal(expected)},sha: b"{sha}",limit: {n},width: {width})\n'
    (w/'wire_test.lsrk').write_text(body)
