"""Only four result sign bits in the committed corpus depend on the host."""
import re

def reference_rows(rows,mask):
    result=[]
    for line in rows:
        match=re.fullmatch(r'co_wide_case\(op: ([67]),words: b"([^"]+)",ok: true\)',line)
        if match:
            raw=bytearray.fromhex(match[2].replace('\\x',''))
            for j in range(0,24,8):
                left=int.from_bytes(raw[j:j+8],'little')
                right=int.from_bytes(raw[j+24:j+32],'little')
                if {left,right}=={0,1<<63}:
                    bit=(2 if match[1]=='7' else 0)+(left>>63)
                    raw[j+55]=128*((mask>>bit)&1)
            line=line.replace(match[2],''.join(f'\\x{x:02x}' for x in raw))
        result.append(line)
    return result
