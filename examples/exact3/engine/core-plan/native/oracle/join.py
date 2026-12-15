"""One private graph. Keep reachable vendor declarations in published order."""
from pathlib import Path
import re

names = """
base/fields base/text base/number base/ascii
schema/types schema/common schema/numbers schema/rotation schema/detents
num/records num/decimal num/writer num/lib num/digits num/text num/utf8
color/common color/math color/trig
motion/types motion/wasm_runtime motion/velocity motion/word motion/easing motion/math motion/spring
motion/property motion/transition motion/parse
""".split()


def identifiers(src):
    return set(re.findall(r'\b[A-Za-z_]\w*\b',re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"','',src)))


def dependencies(src):
    declarations={}
    for name in names:
        text=Path('vendor/'+name+'.lsrk').read_text()
        items=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)',text,re.M))
        for pos,m in enumerate(items):
            end=items[pos+1].start() if pos+1<len(items) else len(text)
            assert m[1] not in declarations,m[1]
            declarations[m[1]]=text[m.start():end].removeprefix('@export_abi\n')
    needed=identifiers(src)
    todo=list(needed)
    while todo:
        key=todo.pop()
        if key in declarations:
            found=identifiers(declarations[key])-needed
            needed.update(found)
            todo.extend(found)
    return '\n'.join(v for k,v in declarations.items() if k in needed)+'\n'


def join(files):
    src='\n'.join(Path(f+'.lsrk').read_text() for f in files)+'\n'
    return Path('../types.lsrk').read_text()+'\n'+dependencies(src)+src


def projection():
    # The lead already supplies decimals, text, num records and writer.
    src='\n'.join(path.read_text() for path in sorted(Path('.').glob('*.lsrk')))
    text=dependencies(src)
    units=re.split(r'(?=^(?:pub )?(?:fn|record|const|sum) )',text,flags=re.M)
    blocks=['']
    for block in units:
        m=re.match(r'(?:pub )?(?:fn|record|const|sum) (\w+)',block)
        if not m: continue
        key=m[1]
        if key.startswith('base_') and not key.startswith('base_ascii'): continue
        if key.startswith('Num'): continue
        if key in ('SC_NONE','sc_flag'): continue  # sites schema projection
        if (blocks[-1]+block).count('\n')>1200: blocks.append('')
        blocks[-1]+=block
    return blocks


if __name__=='__main__':
    for i,block in enumerate(projection()):
        Path(f'vendor/join{i}.lsrk').write_text(block)
