"""One private graph. Keep reachable vendor declarations in published order."""
from pathlib import Path
import re

names = """
base/fields base/radix base/text base/number base/ascii
schema/types schema/common schema/numbers schema/rotation schema/detents
num/records num/decimal num/writer num/lib num/digits num/text num/utf8
base/libm/binary base/libm/cube base/libm/elementary base/libm/fused base/libm/integral base/libm/logarithm base/libm/power base/libm/remainder base/libm/roots base/libm/selection base/libm/single base/libm/trig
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
    body=dependencies(src)
    for key in ('exp','expm1','sin','cos'):
        body=body.replace(f'pub fn base_{key}(',f'@export_abi\npub fn base_{key}(')
    return Path('../types.lsrk').read_text()+'\n'+body+src


def projection():
    # The lead already supplies decimals, text, num records and writer.
    src='\n'.join(path.read_text() for path in sorted(Path('.').glob('*.lsrk')))
    text=dependencies(src)
    units=re.split(r'(?=^(?:pub )?(?:fn|record|const|sum) )',text,flags=re.M)
    # The lead already joins integral and remainder for clocks.
    math_names=set()
    for path in Path('vendor/base/libm').glob('*.lsrk'):
        if path.stem not in ('integral','remainder'):
            math_names.update(re.findall(r'^(?:pub )?(?:fn|const|record) (\w+)',path.read_text(),re.M))
    blocks=['']
    for block in units:
        m=re.match(r'(?:pub )?(?:fn|record|const|sum) (\w+)',block)
        if not m: continue
        key=m[1]
        if key.startswith(('base_', 'BASE_')) and key not in math_names and not key.startswith('base_ascii'): continue
        if key.startswith('Num'): continue
        if (blocks[-1]+block).count('\n')>1200: blocks.append('')
        blocks[-1]+=block
    return blocks


if __name__=='__main__':
    for i,block in enumerate(projection()):
        Path(f'vendor/native{i}.lsrk').write_text(block)
