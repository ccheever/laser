"""Authored boundaries and reproducible variations, beside the harvested corpus."""
from random import Random
from pathlib import Path
import struct
rng=Random(1139)
samples=[]
def add(prefix,*cases):
    for case in cases:
        samples.append(prefix+case+'\n')
add('component App\n  parts', '',':\n    surface: paint shape space\n    if: layout',
    '\n    name:', '\n    name: if','\n    @','\n    first = nope',
    '\n    first: a\n    first: b','\n    first: a\n    first: b\n    last:',
    '\n    name: x 4', ' 4')
add('theme','',':\n  x="blue"\n  y="red"', '\n  a="é"\n  a="x"','\n  name',
    '\n  @','\n  x=foo','\n  x=42','\n  x="ok"\ntheme\n  y="wow"','\n  a="a" b=2')
add('color-profile ','--foo src="a" rendering-intent="x"','-x','foo','--','--3',
    '--a src="x" src="y"', '--x\ncolor-profile --x','--x\ncolor-profile --y')
for owner in ('decoration','atom'):
    add(owner+' ', 'X','X a="x" b=0','X\n  a="x"\n  b=0','X a=1 a=1','if','0',
        'X:\n  name="ok"','X a=1\n  a=1','X a=1\n  :hover\n    color="red"')
add('keyframes ', 'if','X','X:\n  To, FROM, 1.25%, 100%, 0% opacity=0 rotate="r"\n  to color=accent()',
    'Name\n  101%','X\n  2','X\n  from\n    x=1','X\n  Bad','X\n  50% x',
    'X\n  from x=1 x=1','X\n  from x=true','X\n  from x=foo','X\n  from x=1px')
for prefix,indent in [('style X:\n  ','  '),('component App\n  view\n    text "hi"\n      ','      ')]:
    for state in [':active',':hover',':focus-visible',':disabled',':checked',':focus',':hover:active',
                  '::placeholder','::selection','::backdrop','::color-swatch','::slider-fill','::slider-track',
                  '::slider-thumb','::after','::before','::bad','::',':hover::slider-thumb',
                  ':active::slider-thumb',':checked::slider-thumb',':active::selection']:
        add(prefix,state+':\n'+indent+'  color="red"')
    for state in [':hover','::selection',':active::slider-thumb']:
        for body in ['', ' { }','\n  color=1\n  color=2','\n  /- color=1\n  a=1','\n  :active','\n  ::selection','\n  child','\n  color=1\n'+state+'\n  color=2']:
            add(prefix,state+body.replace('\n','\n'+indent))
for i in range(32):
    names=['abc','foo','field','k','name']
    rng.shuffle(names)
    add('component App\n  parts:\n','\n'.join('    '+x+': '+' '.join(rng.choices(names,k=1+i%4)) for x in names[:1+i%5]))
    add('keyframes Fade\n  ',','.join(str(rng.randint(0,105))+'%' for _ in range(1+i%6))+' opacity=1')
Path('cases.bin').write_bytes(b''.join(struct.pack('<4I',len(s.encode()),1,1,77)+s.encode() for s in samples))
print(len(samples),'boundary and seeded sources')
