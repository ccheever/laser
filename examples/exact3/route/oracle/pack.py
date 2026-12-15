"""Generate the same K operations over little-endian byte loans for all three arms.

Pilot represents Slice[u32] by a vector of tagged values and copies it on
every call. Only h (route) and a (vendored location) are word loans. Keep
the original word indices, including the bounds check on every byte.
"""
from pathlib import Path
import re

HEAD = """fn rtWord(p: u32, h: Slice[u8]) -> u32:
  facets no_gc, fuel
  let x=p*4
  return as_u32(h[x])|(as_u32(h[x+1])<<8)|(as_u32(h[x+2])<<16)|(as_u32(h[x+3])<<24)

"""


def get(match):
    name, pos = match.groups()
    assert re.fullmatch(r"[\w+]+", pos), pos
    return "(" + "|".join(
        f"(as_u32({name}[({pos})*4+{byte}])<<{byte*8})" for byte in range(4)
    ) + ")"


def read(s):
    # Evaluate a computed subscript only once.
    if 'h[h[' in s or 'h[rtGet' in s:
        return re.sub(r'h\[(h\[a\+2\][+][in]|rtGet\(.+?\))\]',
                      lambda m:'rtWord(p: '+m[1].replace('h[a+2]', 'rtWord(p: a+2, h: h)')+', h: h)',s)
    return re.sub(r'\b([ah])\[([^\[\]]+)\]',get,s)


def lower(i,line):
    line=line.replace("Slice[u32]","Slice[u8]")
    line=re.sub(r'\b([ah])\.len',r'(\1.len/4)',line)
    m=re.fullmatch(r'(\s*)(.*?)([ha])\[((?:[^\[\]]|\w\[[^\]]+\])+)\]=(?!=)(.*)',line)
    if not m:
        return read(line)
    spaces,cond,name,pos,value=m.groups()
    out=[]
    if cond:
        assert cond.rstrip().endswith(":")
        out.append(spaces+read(cond.rstrip()))
        spaces+='  '
    out.extend([spaces+f'let pos{i}=('+read(pos)+')*4',spaces+f'let val{i}: u32='+read(value)])
    out.extend(f'{spaces}{name}[pos{i}+{j}]=as_u8((val{i}>>{j*8})&255)' for j in range(4))
    return '\n'.join(out)


src=Path('route.lsrk').read_text().splitlines()
Path('packed.lsrk').write_text(HEAD+'\n'.join(lower(i,l) for i,l in enumerate(src))+'\n')
