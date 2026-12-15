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
add('use ', '{ A, B as C, } from "./a"', '{\n  A,\n  B\n} from "./a"', '{} from ""',
    '{ /- A, B as C } from "lib"', '{ A B }', '{A as}', '{A,\n','{A} from nope')
add('app ', 'X', 'X uses []', 'X uses [routes, timers, storage, x, http("https://a"), /- z,]',
    'Y uses [/- http(0)]','X uses [http(y)]','X uses [http("h"]','X uses','X uses [routes x]',
    'X\napp Y','if','X z')
add('data ', 'x: number = 1','x: string from "items.json"','x: bool from 42','x: number x',
    'x: number = 1\ndata x: string from "b"','x: number where x > 0 from "./x"','x bool')
add('component App\n  ', 'fragment row(x, y: string,):\n    text y','fragment row(a) { }',
    'fragment row\n  fragment row','fragment row(x: string)\n    text x\n  fragment row()',
    'chrome:\n    title="wow"\n    tab-bar=x\n    bar=y\n    scroll-edge=primary',
    'chrome:\n    /- title=0\n    title=1','chrome:\n    foo=1','chrome:\n    scroll-edge=nope',
    'chrome { title="X" }','chrome:\n    title = 0 1',
    'query q = from x in xs where x order by x desc limit 4',
    'query q =\n    from x in xs\n    where x > 0\n    order by x asc\n    limit 8',
    'query q = from row in xs limit 1','query q = nope','query q = from x in xs order x',
    'resource r = load Net.index()', 'resource r = load MySource()')
add('fn f(x: number) -> number:\n  ', 'x','let y = x\n  y','let a = x\n  let b = a\n  a+b',
    'let x = 1','if true:\n    1\n  else:\n    2',
    'if x:\n    x\n  elif y:\n    y\n  else:\n    z','if x:\n    x',
    'if true:\n  else:\n    2','if x:\n    x\n  else if y:\n    y','if x { x }','let y x')
add('assert ', 'x','f(x) === 2','App() === false','App(x).name === "x"','App(2):\n  x',
    'App():\n  tap()\n  x === 2','App(x=1):\n  /- x === 1\n  tap(0,1,)\n  y === x',
    'App():\n  expect x === 1','App() { tap() }','App():\n  x === 0\n  y === 1','App():')
add('preview ', 'Demo', 'Demo():\n  text "ok"', 'Demo(title="wow"):\n  text "ok"',
    'Demo:\n  provide:\n    x=1\n    /- y=2\n  text x','Demo { text "hello" }','Demo(1)')
view='component App\n  view:\n    '
add(view, 'text "Hello"','h1 "hi"','h6 "last"', 'h7', 'h2 level=3','h1(role="hey")',
    'Child(x=1):\n      text x','Child() { }','text { }','/- text "skipped"\n    text "ok"',
    'let x = 1\n    text x','if x:','if x { }','if x:\n      text "a"\n    else:',
    'if x:\n      text x\n    elif y:\n      text y\n    else:\n      text z',
    'if x:\n      text x\n    else if y:\n      text y','if a:\n      text a\n    else when x:\n      text x',
    'for x in xs:\n      text x','for x,i in xs key=x:\n      text x\n    empty:\n      text "empty"',
    'for x in xs { }','for x in xs:', 'for x in xs key x:', 'for x,i xs:',
    'match x:', 'match x { }','match x:\n      some(v) =>\n        text v\n      none =>\n        text "no"',
    'match x:\n      case A =>\n        text "a"\n      case B =>\n        text "b"',
    'match x:\n      some(x):\n        text x', 'match x:\n      case A => { }')
add('style ', 'Demo { }','Demo = Base with { }','Demo(x: bool) { }','Demo(x bool):',
    'Demo = Base with:\n  x=foo; y=bar','Demo(x: bool,):\n  visible=x\n  /- color="x"',
    'Demo():\n  x=0 x=1', 'Demo():\n  width: 10','Demo():\n  @','Demo():\n  width: "x"',
    'Demo():\n  /- y=a z=b','Demo():\n  x=1;\n  y=2')
for key in ['&:active','&:hover','&:unknown','&:focus','@media (prefers-reduced-motion: reduce)',
            '@media (prefers-color-scheme: dark)','@media (size: small)','when env.reducedMotion',
            '/- &:hover','/- when env.reducedMotion','/- :hover','/- ::selection']:
    add('style Demo:\n  ',key+':\n    color="red"',key+' { }')
api='api Net:\n  '
add(api, 'source x() -> string','source x() -> string:\n    get "u"',
    'url "https://x///"\n  source a() -> string\n  source b(q: number,) as shape Item:\n    post "notes"',
    'source x() -> string:\n    post "/x"\n  header "a" "z"\n  url "https://api"',
    'source a() -> T:\n    url "u"\n    method "FIX"\n    timeout 3\n  timeout 44\n  method "GET"',
    'source x() -> T:\n    get "url"\n  method "PATCH"\n  header a\n  header b\n  delay 40\n  delay 23',
    'url "x"\n  /- source x() -> T:\n    get "/hello"','source x() -> T {}','source a() as T:',
    'url "///"\n  source x() -> T','url "a"\n  source x() -> T\n  url "b"','header $',
    'source x() -> T:\n    timeout = 2','source x() -> T:\n    get a','source x(a) -> T',
    'source x() -> T:\n    post "abc" extra','source x() -> T:\n    header "a" z; timeout 12')
for verb in ['get','post','patch','put','delete']:
    for path in ['/a','b','https://example.com','http://x','']:
        add(api,'url "root/"\n  source item() -> T:\n    '+verb+' "'+path+'"')
add('preview ', '"雪"', '"Demo"():\n  text "ok"', '"Demo"(title="wow"):\n  text "ok"',
    '"Demo":\n  provide:\n    x=1\n    /- y=2\n  text x','"Demo" { text "hello" }','"Demo"(1)')
add('assert App():\n  ', 'do tap(1,2,)\n  expect x === 1', '/- do tap()\n  do tap\n  expect y',
    'do a(1 2)', '/- expect x === 1', 'do tap()\n  expect x === 1\n  expect y === z')
add('fn f() -> number:\n  ', '1\n  2','let y=1\n  if x:\n    y\n  else:\n    0')
add('component App\n  action go():\n    match x:\n      ',
    'case some(y):\n        x=y\n      case none:\n        x=0',
    'case some(y) =>\n        x=y','case none =>\n        x=0')
add(view+'match x:\n      ', 'A:\n        text "a"\n      B:\n        text "b"',
    '/- A:\n        text x','some(y):\n        text y\n      some(z):\n        text z',
    'none:\n        text x\n      none:\n        text y',
    'some(y):\n        text y\n      none:\n        text "none"', 'A { }')
add('component App\n  resource r = ', 'Net.index() as shape T','MySource() as shape T','Net.1')
add('api Net:\n  url "root"\n  source index() -> T\ncomponent App\n  resource r = ',
    'Net.index()','Net.other()','Net.index() as shape T')
add('style Demo():\n  ', 'x: foo', 'x=1 y=2', '/- x=1', '/- :hover:\n    x=2',
    '::selection:\n    x=v', '&:hover:\n    x=v y=v','when env.reducedMotion:\n    y=2',
    '@media (prefers-reduced-motion: reduce):\n    opacity=0')
add(view, 'text "caption"\n      color="red"\n      opacity=1',
    'text "caption"\n      color="red"\n      text "child"',
    'h2 "hi" aria-level=3','h6 "six"\n      :focus-visible\n        color="a"',
    'for x in xs key=x:', 'for x in xs key=x { }',
    'if x:\n      text x\n    else { }','Child(a=1)\n      text y',
    'match x:\n      case none:\n        text "no"\n      case some(y):\n        text y')
add('style s():\n  ','color=foo\n  /- x=1\n  y=1','x=1 y=2\n  x=3',
    '&:active:\n    y=1\n  &:active:\n    y=2','@media (x):','@media (x: )')
add('use ', '{ /- A, /- B, C as D } from "f"','{ A as B, A as C } from "file"')
add(api,'source getItems(q: number) -> Item:\n    post "a"\n    get "b"\n  header "a"\n  method "GET"',
    'source bad(a: bool, b: number,) -> T:\n    /- timeout 1',
    'source list() -> T:\n    get "x"\n  url ""','/- url "x"\n  source name() -> T')
# Both conflicting attributes in each order. The first span wins.
add('component H:\n  view:\n    ', 'h1 role="heading" aria-level=2 "hi"',
    'h1 aria-level=2 role="heading" "hi"', 'h6 role="banner" aria-level=1',
    'h6 aria-level=1 role="banner"', 'h1 role="heading"', 'h1 aria-level=2')
for base in ('','/','///','x','x/','x///'):
    add(api, f'url "{base}"\n  source row() -> T:\n    get "p"',
        f'url "{base}"\n  source row() -> T')
# Inputs that separated kmutate survivors from Rust. The first group are
# edge or harvested inputs copied verbatim (no newline is appended).
samples.extend([
    'api Net:\n  /- url "x"\n  source name()',
    'app Y } [/- http(0)]\n',
    'app foo z\n',
    'assert',
    'assert foo():\n  do a(1 2)\n',
    'assert App():\n  /- do',
    'component App\n  fragment rowx: string)\n    text x\n  fragment row()\n',
    'keyframes Fade\n  12%,12%,72%,43%,75% "Z"=1\n',
    'api Net"Z"\n  source getItems(q: number) -> Item:\n    post "a"\n    get "b"\n  header "a"\n  method "GET"\n',
    'fn f() -> number:\n  let =1\n  if x:\n    y\n  else:\n    0\n',
    'app X uses [\n(y)]\n',
    'data.value',
    'component App\n  view:\n    match x:\n      case none:\n        text "no"\n      case some(',
    'style Demo /-  Base with:\n  x=foo; y=bar\n',
    'style Demo:\n  &:active true }\n',
    'component App\n  action go():\n    match x:\n      "Z" some(y) =>\n        x=y\n',
    'assert App(1, 2',
])
# Authored for the remaining survivors: a source without a url line, a
# later duplicate profile behind descriptors, entry and provided-name
# duplicates where a second error is also pending, heading lookalikes,
# prefix-only attribute names and a header line with trailing text.
add(api, 'source x() -> T:\n    timeout 3', 'source x() -> T:\n    header "a" "b"')
add('color-profile --aa\ncolor-profile --bb\ncolor-profile --bb', ' src="x"',
    ' rendering-intent="y" src="x"')
add('theme', '\n  x="ok"\ntheme\n  a="a"\n  a="b"', ' foo\n  a="b"', ': x\n  a="b"')
add(view, 'h12 "hi"', 'x1 "hi"', 'h1x role="x"', 'h1 aria-levelx=2 "hi"', 'h1 roles="x" "hi"',
    'h2 rol="x" aria-leve=1')
add('decoration X', ' ab=1 a=2', ': a=1', ' a=1 ab=2')
add('preview "Demo":\n  provide:\n    x=1\n    ', 'x=2\n  text x', 'xy=2\n  text x')
add(api, 'url "https://x"\n  method "POST"\n  source a() -> T:\n    pointer "/d"\n  source b() -> T:\n    pointer "/e"',
    'method "POST"\n  source a() -> T:\n    pointer "/d"')
Path('cases.bin').write_bytes(b''.join(struct.pack('<4I',len(s.encode()),1,1,77)+s.encode() for s in samples))
print(len(samples),'boundary and seeded sources')
