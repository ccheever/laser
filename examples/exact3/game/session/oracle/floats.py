"""Class comparison for computed NaNs. Preserve signed zero and raw wire inputs."""
def nan(bits,width=32):
    return int(bits)&((1<<(width-1))-1) > {32:0x7f800000,64:0x7ff0000000000000}[width]

def equal(expr,bits,width=32):
    if nan(bits,width):
        mask,inf=(2147483647,2139095040) if width==32 else (9223372036854775807,9218868437227405312)
        return f'({expr}&{mask})>{inf}'
    return f'{expr}=={bits}'

def observations(text):
    # The Rust encoder writes the results of perimeter arithmetic as LE
    # words. Normalize those words together with their tabular equivalents.
    # Phase and rectangle words are supplied inputs and stay byte-exact.
    out=[]
    for line in text.splitlines():
        v=line.split()
        if v[0]=='colours':
            n,c=map(int,v[3:5])
            buf=bytearray.fromhex(v[6][1:])
            assert len(buf)==29+16*n+12*c
            for j in range(c):
                k=7+9*n+j*2+1
                start=29+16*n+12*j+8
                raw=int(v[k])
                bits=raw&0xffffffff
                assert bits==int.from_bytes(buf[start:start+4],'little')
                if nan(bits):
                    v[k]=str((raw&~0xffffffff)|0x7fc00000)
                    buf[start:start+4]=(0x7fc00000).to_bytes(4,'little')
            v[6]='x'+buf.hex()
            line=' '.join(v)
        out.append(line)
    return '\n'.join(out)+'\n'
