const assert = require("node:assert/strict")
const fs = require("node:fs")
const {execFileSync} = require("node:child_process")
const sections = ['@header:\n      text "Title"', '@header', '@header:', '@header()', '@loading when busy',
  '@grid(columns=2)', '@grid(columns=2, gap=8) when active:\n      div\n      div',
  '@rows for item in rows key=item.id:\n      text item\n    div',
  '@grid(columns=2) for item in rows key=item.id:\n      text item\n    @footer',
  '@header:\n      @icon:\n        div\n    @footer', '@custom:\n      if ok:\n        div',
  '@error when fail:\n      text error', '@sticky:\n      div\n    @sticky:\n      div',
  '@header {\n      div\n    }'].map(body=>'component Foo:\n  view:\n    '+body+'\n')
const fnResults=[]
for (const head of ['fn grade(n: number) -> number:', 'fn grade(n: number) -> number =']) {
  for(const entry of ['', '  let twice = n + n\n', '  let k = n\n  let twice = k + n\n']) {
    for(const result of ['n', 'if n > 0:\n    n\n  else:\n    0',
       'if n > 0:\n    let x = n\n    x\n  elif n < 0:\n    0 - n\n  else:\n    0',
       'if n > 0:\n    if n > 9:\n      9\n    else:\n      n\n  else:\n    let y = n - n\n    y',
       'if n > 0:\n    1\n  elif n < 0:\n    2\n  elif n == 0:\n    3\n  else:\n    4']) {
      fnResults.push(head+'\n'+entry+'  '+result+'\n')
    }
  }
}
const pageResults=[]
for (const [params,ty] of [['page','string'], ['(page,prev)','number'], ['(\n      page,\n      prev\n    )','number']]) {
  for(const [condition,yes,no] of [['page.hasMore','page.endCursor','none'],['page.more','some((prev ?? 0) + page.items.length)','none'],
      ['page.count > 0', 'some(page.id)', 'page.more ? some(page.last) : none'],['ready and page.done','none','some(1)']]) {
    const start='component App:\n  resource feed = fetch(cursor ?? 0, kind)\n    pages cursor: '+ty+'\n    next '+params+' => '+condition
    for(const sep of [' ', '\n      ']) pageResults.push(start+sep+'? '+yes+sep+': '+no+'\n    limit 13\n    as shape Page\n')
  }
}
const invalidNodes=['{tag}', 'text "ok"\n    {line}', 'button testId="a"{rows}', 'list {attrs}', 'text {value}', 'list({args}):\n      div', 'Other() { content }',
  'if ok\n    text "always"', 'if ok:\n      div\n    else:\n    div', 'if ok:\n      /- div',
  'column gap=8\n      text "a"\n    width=40', 'provide name', 'provide', 'map(items)', 'list.map(f)', 'rows.forEach(x)', 'filter(items)',
  'case tag', 'else:', ':disabled:', 'width=8', 'text \x60ok \\q\x60', 'text \x60\x24{$}\x60', 'text \x60\x24{"\\q"}\x60']
const invalidStatements=['let in = 1','let a 1', 'let x =', 'save', 'x += 1', 'save x', 'if ok\n    n = 1',
  'if ok:\n      n = 1\n    else:\n    n = 2', 'if ok:\n      n = 1\n    else if ok:\n      n = 2',
  'if ok:\n      let in = 1', 'if ok:\n      save', 'if ok { save() }', 'send data = get',
  'match x:\n      case some(n):\n        save(n)', 'match x:\n      case none:\n        save()',
  'match x:\n      case none:\n        save()\n      case none:\n        save()']
const marks=[]
for(const attr of ['part="face"', 'part=name', 'color="red" part="face" padding=8', 'part="é"', 'part=""']) {
  for(const node of ['div '+attr,'column:\n      text label '+attr, 'div('+attr+')','Panel():\n      div '+attr,
    'if ok:\n      div '+attr+'\n    else:\n      text "other" part="base"', 'for row in rows key=row.id:\n      div '+attr,
    'match x:\n      case Added(y):\n        div '+attr+'\n      case _:\n        text "no" part="face"',
    'div part="base":\n      Panel():\n        div '+attr+'\n      text part="last" "end"', '/- div '+attr+'\n    div'])
    marks.push('component Card:\n  parts:\n    face: paint\n  view:\n    '+node+'\n')
}
const scenarios=[]
for (const args of ['', 'initial=0', 'x=1, title="ok",', 'ready, /- title=name, initial=seed', '42', '1+2', 'flag=true, flag=false']) {
  for (const step of ['do inc','expect active','do set(1,2,)\n  expect count === 3\n  expect done',
      'do inc()\n  /- do inc()\n  /- expect n === 99\n  expect n === 1', 'do send(row.name, value + 1)',
      'do next\n  do save\n  expect saved === true', 'do bad(', 'expect ready ===', 'wrong step'])
    scenarios.push('assert Counter('+args+'):\n  '+step+'\n')
}
const parens=['outlet(nav)', 'div(autofocus, title)', 'scroll(document)', 'input(multiple)', 'text(title, color)',
  'button("x", /- press=save, press=send)', 'text(/- label, "other")', 'div(left, left)', 'input(/- autofocus, autofocus)',
  'div(1, 2, color="red")', 'div(width=40, 2, title)', 'div(color="red", /- color="blue")', 'text(title, title, title)',
  'div(ios.width=1)', 'div(part="base", label)', 'div(autofocus, autofocus)']
const cases = [
  ...scenarios,
  ...parens.map(node=>'component Main:\n  view:\n    '+node+'\n'),
  ...marks,
  'routes nav:\n  home "/" {screen}\n',
  ...invalidNodes.map(body=>'component A:\n  view:\n    '+body+'\n'),
  ...invalidStatements.map(body=>'component A:\n  action go:\n    '+body+'\n'),
  ...pageResults,
  ...['? 1\n      : 2\n      foo','? 1\n      2','? 1\n      :','? 1 : 2'].map(arms=>
      'component App:\n  resource feed = fetch()\n    pages cursor: number\n    next p => p.ok\n      '+arms+'\n    limit 2\n    as shape Page\n'),
  ...fnResults,
  ...['if ready:', 'if ready:\n    1', 'if ready:\n    1\n  else:', 'if ready:\n    1\n  else if ok:\n    2',
      'let x 1\n  x', 'let x = 1\n  x\n  x', '1\n  2', 'if ready:\n    1\n  elif ok:\n    2',
      'let x = 1\n  if x:\n    1\n  else:\n    2\n  3'].map(body=>'fn f() -> number:\n  '+body+'\n'),
  ...['Card', 'Card(flag: bool)', 'Card = Panel with'].flatMap(header=>
    [':hover:\n    opacity=0.9',':active\n    color="red"\n    padding=8px',':focus-visible:\n    scale=0.9',
     ':active:\n    color="red"\n  padding=8', 'padding=8\n  :hover:\n    opacity=0.8',
     ':hover:\n    opacity=0.5\n  :active:\n    opacity=0.4',
     ':hover:\n    opacity=0.5\n  :hover:\n    color="blue"', ':active:\n    opacity=flag',
     ':active:\n    opacity=(flag ? 0.4 : 0.9)', ':invalid:\n    x=1', ':hover:active:\n    x=1',
     ':hover:', '/- :hover:\n    opacity=0.9\n  padding=8', ':active:\n    /- color="x"\n    x=3',
     ':disabled:\n    opacity=0.4', ':checked:\n    x=3', ':active:\n    padding=8 padding=9',
     '::icon:\n    color="red"', ':active::icon:\n    color="red"', 'when env.reducedMotion:\n    :active:\n      opacity=1'
    ].map(body=>'style '+header+':\n  '+body+'\n')),
  'component App:\n  mutation save\n  mutation save\n',
  ...['"red"', '*"red"', '"red" | "green"', '*"red" | "green"', '"red" | *"green"',
      '"red" | "" | *"blå"', '"a" | "x|y" | "z"', '"one" | "two" | "three" | *"four"'
  ].flatMap(values=>['','component App:\n  view:\n    div\n', 'type Card = {shade: Colour}\n',
      'enum Alpha = "a" | *"b"\n','enum Colour = "replacement"\n'].map(
        rest=>'enum Colour = '+values+'\n'+rest)),
  ...['*', '*No', '"a" |', '"a" | 1', '"a" | "a"', '*"a" | *"b"', '"a" "b"',
      '"a" | *"a"', '*"x" | *"x"', '42', '"z" | A', 'false | "x"'
  ].map(values=>'enum Sort = '+values+'\n'),
  '/- enum Sort = *"x" | "y"\nenum Sort = "z"\n',
  'enum Sort = "x" | "y"\n/- enum Sort = "z"\n',
  'enum Sort = "x" | "y"\ncomponent App:\n  state order: Sort = "x"\n',
  'enum Sort = "x" | "y"\ncomponent App(order: Sort):\n  view:\n    text order\n',
  'enum Sort = "x" | "y"\nfn test(x: Sort) -> Sort = x\n',
  'component App {}\n','component App(title: string) {\n  view {}\n}\n',
  'component App:\n  view {\n    div\n  }\n',
  ...['stat count = 0','states','actions:', 'resources:', 'derives', 'mutations', 'views',
      'timers', 'interval 30', 'timer every=500 when=on action=save', 'timer', 'contract:',
      'propses:', 'prop name: string','weird', 'then','foo: value','écran','"member"', '34',
      'view extra', 'view: extra','slot "name"','slot header extra','slot let','/-','/- 1',
      '/- /- view:', '/-\n  view:\n    div', '/- weird:\n    not a member\n  state value = 2',
      '/- contract:\n    not a member\n  view:\n    div',
      '/- members "unused"\n  view:\n    text 3',
      '/- provide:\n    bad syntax\n  view:\n    div',
      '/- always test:\n    ???\n  state x = 1',
      ...['else empty()', 'as shape Item','then noop()', 'refreshes result', '+ other', 'or b',
          'and c', 'whatever'].map(tail=>'state a = b\n    '+tail)
  ].map(body=>'component App:\n  '+body+'\n'),
  ...['reads','writes additive','destroys closed','writes closed additive idempotent'].flatMap(
    flags=>['', ' returns total', ' fails when broken', ' available when ready',
      ' returns count + 1 fails when empty available when ready',
      '\n    returns data\n    fails when broken\n    available when ready'].map(
      clauses=>'component App:\n  tool save '+flags+' "Update café" = store'+clauses+'\n')),
  ...['save', 'save red', 'save reads additive', 'save writes closed closed',
      'save reads', 'save reads "desc"', 'save reads "desc" =', 'save reads "desc" = save fails',
      'save reads "desc" = save returns', 'save reads "desc" = save returns x returns y',
      'save writes "desc" = save available when ready fails when broken',
      'save writes "desc" = save\n    returns count\n    stray'].map(
      body=>'component App:\n  tool '+body+'\n'),
  'component App:\n  derive first = 2\n  tool save writes "d" = go returns first fails when bad\n  members "extra"\n  derive later = 1\n',
  'component App:\n  /- tool save reads "d" = go returns value\n  members "extra"\n',
  'members App:\n  tool save reads "d" = go returns value\n',
  ...['requires ready','requires true\n  requires n > 0','requires','requires ready extra',
      'always "constants":\n    expect state flag == false',
      'after "tick" "deltas":\n    expect state n == old - -0.5\n    only writes n',
      'never refuses "bare":','always "bad":\n    expect old()',
      '/- requires\n  state value = 2','/- always "bad":\n    stray\n  state value = 2'
  ].map(body=>'component App:\n  '+body+'\n'),
  ...['', ' where t.active', ' where t.age > 19'].flatMap(where=>
    ['', ' order by t.name',' order by t.age desc', ' order by t.cost asc'].flatMap(order=>
      ['', ' limit 5', ' limit count+1'].map(limit=>
        'component List:\n  query result = from t in rows'+where+order+limit+'\n'))),
  ...['from i in items\n    where i.ok\n    order by i.name desc\n    limit 4',
      '\n    from row in result\n    where row.ok\n    limit 1',
      'from i in items limit 3 order by i', 'from i in items order down', 'from i in items order by',
      'from i in items where', 'from i in items limit', 'foo', 'from', 'from r', 'from r in'
  ].map(body=>'component List:\n  query visible = '+body+'\n'),
  'component List:\n  query foo = from n in f(1) where q(n)\n  members "extra"\n',
  'component List:\n  /- query foo = from n in rows where ready\n  members "extra"\n',
  'component List:\n  query foo = from n in rows; state z = 2\n',
  'component List:\n  query foo\n',
  'component List:\n  query = x\n',
  ...['label', 'label()', 'label(title)', 'label(title: string, count, cb: action,)',
      'label(xs: number[], cb: action(string), value: User?)'].flatMap(sig=>
    ['', '    text title\n','    container:\n      text count\n    div\n',
     '    Widget(x=title)\n', '    if ready:\n      text title\n    else:\n      div\n'].map(
      body=>'component App:\n  fragment '+sig+':\n'+body+'  view:\n    div\n')),
  ...['x:\n    div\n  fragment x:\n    div','a {','a(foo','a(name: string',
      'a(foo,,bar):','a(foo bar):','a() extra', '()','x:\n    div\n  fragment x:\n    if'
  ].map(body=>'component App:\n  fragment '+body+'\n'),
  'component Z:\n  fragment z(x):\n    div\n  fragment a(y):\n    text y\ncomponent A:\n  fragment z:\n    div\n',
  'component App:\n  /- fragment title(foo):\n    text foo\n  fragment title:\n    div\n',
  'component App:\n  fragment title:\n    text value\n  /- fragment title(foo):\n    text foo\n',
  'component App:\n  fragment title:\n    text value\n  view:\n    title()\n',
  ...['ready()', 'submit(name: string)', 'pick(number, string,)', 'pick(item: User, cb: action(number))',
      'pick(rows: Item[], index: number, done: action())', 'tick', 'tick(', 'tick(string', 'tick() more', '()'
  ].map(event=>'component App:\n  event '+event+'\n'),
  ...['in name: string','in name: string = "x"','in cb: action(number)','in-out x: string','out old: string',
      'in', 'in name','in count: number =', 'in count: number extra',
      'inject:\n    title: string = "text"', 'props:\n    title: string = "text"',
      'props:\n    first: number = 1\n    second: number = 2',
      'in name: string; event go(string)', 'in z: number = 0\n  event call()\n  in a: number = 1',
      '/- in name: string = "x"\n  event next()', '/- event foo(number)\n  in title: string',
      'in name: string where !isEmpty = "ok"\n  state age: number where -4..9 = 2 persist'
  ].map(body=>'component App:\n  '+body+'\n'),
  ...['0..1', '-0..1', '-2.25..0', '-8..-4.5','!isEmpty', '9..-1','!empty', 'low..1','1..high','3'].flatMap(
    rule=>['component A:\n  in size: number where '+rule+' = 0\n',
      'component A:\n  props:\n    size: number where '+rule+' = 0\n',
      'component A(size: number where '+rule+' = 0):\n  view:\n    div\n',
      'component A:\n  state size: number where '+rule+' = 0\n',
      'data count: number where '+rule+' = 0\n']),
  ...['', 'action(number','action(string,', 'action(number string)', 'number??', 'number['].flatMap(
    ty=>['component C:\n  in price: '+ty+'\n', 'component C:\n  event price(value: '+ty+'\n',
      'component C:\n  state price: '+ty+' = 0\n','component C:\n  fragment price(value: '+ty+'):\n    div\n']),
  ...['0..1','-0..3.25','!isEmpty', '9..-1','!empty', 'low..1','1..high','3'].flatMap(
    rule=>['type Size = {width: number where '+rule+', height: number}\n',
      'fn scale(x: number where '+rule+') -> number = x\n',
      'fn scale(x: number) -> number where '+rule+' = x\n',
      'component App:\n  action move(x: number where '+rule+'):\n    count = x\n']),
  'fn scale(x: number where -4..4, y: number where 1..10) -> number where 0..8 = x+y\n',
  'type Size = {width: number where 1..100, height: number where 0..80}\n',
  'component App:\n  action update(name: string where !isEmpty, n: number where 0..20):\n    requires n > 0\n    count = n\n',
  '/- fn scale(x: number where 0..9) -> number where 0..20 = x\ncomponent App:\n  view:\n    div\n',
  'component App:\n  /- action save(n: number where 0..100):\n    count = n\n  state value = 2\n',
  ...['requires ready','requires ready\n    count = 1','requires ready\n    requires n > 0\n    count = n',
    'requires n > 0\n    if ok:\n      count = n\n    else:\n      count = 1',
    'requires ready\n    requires = n','requires ready\n    requires(n)',
    'requires ready\n    /- requires other\n    x = n', 'requires ready\n    /- x = n\n    y = n',
    'requires','requires ok extra','requires 1 +'].map(body=>'component App:\n  action save(n: number):\n    '+body+'\n'),
  ...sections,
  'fn f() -> number where 1..5 = 3\n',
  ...['mount','when ready','when true','key=revision','when open key=track.id'].flatMap(
    gate=>['play(tracks)', 'play(tracks, bpm=120, ended=done)', 'play([track], swing=n+1, loop=true)',
      'play(load(x), bpm=tempo, ended=stop, volume=level)'].map(
      body=>'component App:\n  sequence intro '+gate+':\n    '+body+'\n')),
  ...['play()', 'play(bpm=120)', 'play(tracks, other)', 'play(tracks, ended=1)',
    'play(tracks, ended=x, ended=y)', 'other(tracks)', 'tracks', 'play(a)\n    play(b)'].map(
      body=>'component App:\n  sequence intro mount:\n    '+body+'\n'),
  'component App:\n  sequence intro:\n    play(tracks)\n',
  'component App:\n  sequence intro mount:\n',
  'component App:\n  sequence intro mount:\n    play(tracks)\n  members "extra"\n',
  'component App:\n  /- sequence intro mount:\n    play(tracks)\n  state a = 1\n',
  'members App:\n  sequence intro mount:\n    play(tracks)\n',
  ...['radius: length = "radius.md" range="0..40" step=1', 'shade: box-shadow = "raised"',
    'shade: box-shadow-light = "raised" control="color" label="Shade" group="box" priority=2',
    'if: color = "#eee"', 'name: string = "hello" options="a,b" help="hint"\n    size: length = "8pt" step=0.25',
    'width: length = 2', 'width: length = "x" unknown=1', 'width: length = "x" step=1 step=2',
    'x: color = "a"\n    x: length = "b"', 'x: color = "a" help=bad', 'x: color "z"',
    'x color = "z"', 'x: 2 = "a"', 'x: color = "z" step', 'x: color = "z" 12',
    'x: box- shadow = "z"'].map(body=>'component Panel:\n  params:\n    '+body+'\n'),
  ...['surface: paint shape space','if: paint','label: text\n    icon: shape paint','body:',
    'body: paint\n    body: shape','header paint','icon: 1','body: paint 1','3: text'].map(
    body=>'component Panel:\n  parts:\n    '+body+'\n'),
  'component Panel:\n  params:\n', 'component Panel:\n  parts:\n',
  'component Panel:\n  /- params:\n    invalid\n  /- parts:\n    empty:\n  view:\n    div\n',
  'component Panel:\n  params:\n    shade: color = "black"\n  parts:\n    icon: shape\n  view:\n    div\n',
  'members App:\n  state a = 1\n', 'members App:\n  state a = 1 persist\n  derive y = a + 1\n  action go:\n    a = 2\n',
  'members App:\n  state a = 1\nmembers Other:\n  state b = 2\n',
  '/- members X:\n  state a = 1\nmembers Other:\n  state b = 2\n',
  'component App:\n  members "./extra.contract"\n  view:\n    div\n',
  'component Host:\n  members "a"\n  state a = 1 persist\n  derive b = 2\n  members "b"\n  action clear:\n    a = 0\n  members "c"\n',
  'component Host:\n  /- members "ignored"\n  /- state a = 2 persist\n  members "a"\n',
  'component Host:\n  /- members 23\n  view:\n    div\n', 'component A:\n  members path\n',
  'component A:\n  members "x" y\n', 'members Bad(name: string):\n  state a = 1\n',
  'members 2:\n  state a = 1\n', 'members X:\n', 'component A:\n',
  'component A:\n  view:\n    div\n  view:\n    div\n', 'component A:\n  slot\n  slot\n',
  ...['props','inject','provide','slot','view','params','parts','members'].map(key=>'members Foo:\n  '+key+'\n'),
  ...['length(x)','x.length','trim(x)','x.trim()','includes(x,"a")','trim(x.trim())','length(x.trim())',
    'x.trim().length','length(trim(x))','x.length + length(x)'].flatMap(expr=>[
      'members A:\n  derive y = '+expr+'\n',
      'component A:\n  derive y = '+expr+'\n  members "b"\n',
      'component A:\n  members "b"\ncomponent B:\n  derive y = '+expr+'\n']),
  'members A:\n  derive y = trim(x)\n  action trim:\n    x = "a"\n',
  'members A:\n  derive y = trim(x)\nfn trim(x: string) -> string = x\n',
  'members A:\n  derive y = x.trim()\nfn trim(x: string) -> string = x\n',
  'members A:\n  derive y = x.length\ncomponent B:\n  derive z = length(x)\n',
  'component A:\n  members "m"\n  derive y = length(x)\n  action length:\n    x = 0\n',
  'component A:\n  members "m"\n  derive y = x.length\n  action length:\n    x = 0\n',
  'component A:\n  /- members "m"\n  derive y = length(x)\n',
  'atom Tag\n  :hover:\n    /- color="green"\n    width=2\n',
  'atom Tag\n  :hover:\n    /- color="green"\n',
  ...['', ' color="red"', ' width=12 color="accent"', ' color=x', ' width=12px',
    ' width=1 width=2', ' color: "red"', ' value', ':\n  color="lime"\n  width=2',
    ':\n  width=2\n  width=3', '\n  width=2\n  /- width=3', ':\n  /- color="red"\n  width=2',
    ':\n  width=3\ncomponent Root:\n  view:\n    div'].map(body=>'decoration Fancy'+body+'\n'),
  ...['', ' prefix="@"', ' link="relative" role="tag"', ' link=x', ' prefix=1 prefix=2',
    ' prefix="@"\n  color="red"', ' prefix="@"\n  /- color="red"\n  width=2',
    ' prefix="@"\n  :hover\n    color="red"', ' link="a"\n  :hover:\n    color="red"\n    width=1\n  :checked:\n    width=2',
    '\n  :hover:\n    /- color="green"\n    color="blue"', '\n  :hover:\n    color=x',
    '\n  :hover:\n    width=1\n    width=2', '\n  :hover:\n    width=1\n  :hover:\n    color="red"',
    '\n  :checked:', '\n  :unknown:\n    width=1', '\n  /- :hover:\n    color="green"\n  width=3',
    '\n  :hover:\n    color="red"\n  color="blue"', '\n  width=1\n  width=2'].map(body=>'atom Tag'+body+'\n'),
  'decoration A x=2\natom Tag prefix="@"\ndecoration B y=1\n', 'decoration 3\n', 'atom 2\n',
  ...['', ' uses []', ' uses [storage,http("https://a.example/"),timers,routes,custom]',
    ' uses [/- timers,storage,storage,/- http("a"),custom,]', ' uses [http("a"),http("b")]',
    ' uses [storage,/- routes]', ' uses [/- storage]', ' uses [custom,custom]'].map(
      caps=>'app Root'+caps+'\ncomponent Root:\n  view:\n    div\n'),
  'app Root\n', 'app Root uses []\n', 'app Root uses [storage,http("https://a.example/"),timers,routes,custom]\n',
  'app Root uses [/- timers,storage,storage,/- http("a"),custom,]\n',
  'app A uses [routes]\ncomponent A:\n  view:\n    div\n',
  'app Root uses [http("a"), http("b"),storage]\n',
  '/- app Root uses [storage]\napp Other uses [routes]\n',
  'app Root\napp Other\n', 'app Root\n/- app Other\n', 'app 1\n', 'app Root uses\n',
  'app Root uses [http(unquoted)]\n', 'app Root uses [/- http(unquoted)]\n',
  'app Root uses [http("origin"]\n', 'app Root uses [a b]\n', 'app Root uses [42]\n',
  'app Root uses [storage\n', 'app Root uses [http]\n', 'app Root ignored\n',
  'component Card(x: number = 1):\n  view:\n    text x\n',
  'component Card(x: number = 2+3, @name, a: string = "title"):\n  view:\n    @name\n',
  'component Card(x: string? = none):\n  view:\n    text x\n',
  'component Card(x: number[] = []):\n  view:\n    text x\n',
  'component Z(x: number = 3, y: string = "z"):\n  view:\n    div\ncomponent A(x: string = "a"):\n  view:\n    div\n',
  '/- component Z(x: number = 3):\n  view:\n    div\ncomponent A(x: number = 5):\n  view:\n    div\n',
  'component App:\n  view:\n    ?\n',
  'component App:\n  view:\n    ?\n    div:\n      ?\n    ?\n',
  'component App:\n  view:\n    text ?\n',
  'component App:\n  state a = ?\n  view:\n    text ?\n    ?\n',
  'component App:\n  /- state a = ?\n  view:\n    ?\n',
  'component App:\n  state a = ?\n  derive b = ?\n  view:\n    div width=?\n',
  'component Block:\n  slot header\n  view:\n    @header\n',
  'component Block:\n  slot header\n  slot header\n  slot footer\n  view:\n    @header\n',
  'component Block:\n  slot\n  slot footer\n  view:\n    children\n    @footer\n',
  'component Block(@header: view):\n  view:\n    @header\n',
  'component Block(@header?: view, @body, @footer?):\n  view:\n    @header\n    @body\n    @footer\n',
  'component Block(a: string, @header: view, x: number):\n  slot footer\n  view:\n    @header\n',
  'component Z(@z):\n  view:\n    @z\ncomponent A(@a):\n  view:\n    @a\n',
  '/- component Z(@z):\n  view:\n    @z\ncomponent A(@a):\n  view:\n    @a\n',
  "component App:\n  chrome:\n    title = \"Title\"\n  view:\n    div\n",
  "component App:\n  chrome:\n    tab-bar = false\n  view:\n    div\n",
  "component App:\n  chrome:\n    bar = \"none\"\n  view:\n    div\n",
  "component App:\n  chrome:\n    scroll-edge = primary\n  view:\n    div\n",
  "component App:\n  chrome:\n    title = x\n    title = y\n  view:\n    div\n",
  "component App:\n  chrome:\n    title = \"Title\"\n    tab-bar = true\n    scroll-edge = primary\n  view:\n    div\n",
  "component App:\n  chrome:\n    scroll-edge = other\n  view:\n    div\n",
  "component App:\n  chrome:\n    unknown = x\n  view:\n    div\n",
  "component App:\n  chrome:\n    title = \"Title\"\n    /- title = \"Other\"\n  view:\n    div\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    get \"/shop\"\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    post \"add\"\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    patch \"https://override.example/path\"\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    put \"info\"\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    delete \"item\"\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    pointer \"/items\"\n    retry 3\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    url \"https://local.example\"\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    method \"PATCH\"\n    header \"B\" \"3\"\n",
  "api shopping:\n  url \"https://shop.example/\"\n  method \"GET\"\n  header \"A\" \"1\"\n  header \"A\" \"2\"\n  source fetch(id: Id<Key>) -> Item:\n    post name\n",
  "api store:\n  source z() -> Item:\n    get \"lookup\"\n  url \"base\"\n  source a() as shape string:\n    pointer \"/a\"\n",
  "api simple:\n  url \"http://example.test/\"\n  source fetch() -> Item\n",
  "api Group:\n  source empty() -> Item\n",
  "api Group:\n  source fetch() -> Item:\n    url \"x\"\ncomponent App:\n  resource r = Group.fetch()\n  view:\n    div\n",
  "routes nav:\n  home \"/\" Home\n    when + else redirect login\n  login \"/login\"\n",
  "component C(p: action):\n  view:\n    div\n",
  "component C(p: action()):\n  view:\n    div\n",
  "component C(p: action(string)):\n  view:\n    div\n",
  "component C(p: action(number, string, bool)):\n  view:\n    div\n",
  "component C(p: action(name: string, value: number)):\n  view:\n    div\n",
  "component C(p: action(action(number), action(), number[3])):\n  view:\n    div\n",
  "component C(p: action(option<string>, string?, number[], Id<Key>)):\n  view:\n    div\n",
  "component C(p: action(enum<\"a\", \"b\">, action(number, action(bool)))):\n  view:\n    div\n",
  "preview \"Panel\":\n  text 1\n",
  "preview \"Panel\":\n  provide:\n    x = 1\n    y = true\n  text 1\n",
  "preview \"Panel\":\n  provide:\n    /- x = 1\n    x = 2\n  text 1\n",
  "preview \"Panel\"():\n  text 1\n",
  "preview \"Panel\"():\n  provide:\n    x = 1\n    y = true\n  text 1\n",
  "preview \"Panel\"():\n  provide:\n    /- x = 1\n    x = 2\n  text 1\n",
  "preview \"Panel\"(width=80, height=40):\n  text 1\n",
  "preview \"Panel\"(width=80, height=40):\n  provide:\n    x = 1\n    y = true\n  text 1\n",
  "preview \"Panel\"(width=80, height=40):\n  provide:\n    /- x = 1\n    x = 2\n  text 1\n",
  "preview \"Panel\"(scheme=\"dark\", text-scale=1.5):\n  text 1\n",
  "preview \"Panel\"(scheme=\"dark\", text-scale=1.5):\n  provide:\n    x = 1\n    y = true\n  text 1\n",
  "preview \"Panel\"(scheme=\"dark\", text-scale=1.5):\n  provide:\n    /- x = 1\n    x = 2\n  text 1\n",
  "preview \"Title\":\n",
  "preview \"Bad\":\n  provide:\n    x = 1\n    x = 2\n  div\n",
  "preview name:\n  div\n",
  "preview \"Empty\" {}\n",
  "preview \"Small\":\n  div\npreview \"Big\":\n  text 2\n",
  "component A:\n  view:\n    with style():\n      text \"child\"\n",
  "component A:\n  view:\n    with style(color=\"red\"):\n      text \"child\"\n",
  "component A:\n  view:\n    with style(color=\"#FFF\", color-scheme=\"dark\"):\n      text \"child\"\n",
  'component Foo:\n  view:\n    let x = 1\n    text x\n',
  'component Foo:\n  view:\n    let end = 2\n',
  'component Foo:\n  view:\n    text "before"\n    let one = 1\n    let two = one + 1\n    text two\n',
  'component Foo:\n  view:\n    column:\n      let a = 1\n      text a\n    text "outside"\n',
  'component Foo:\n  view:\n    if ok:\n      let x = 2\n      text x\n    else:\n      text 0\n',
  'component Foo:\n  view:\n    let name 1\n',
  'component A:\n  view:\n    h1 "A" color="#f00"\n',
  'component A:\n  view:\n    h2 "B"\n',
  'component A:\n  view:\n    h3 "C"\n',
  'component A:\n  view:\n    h4 "D"\n',
  'component A:\n  view:\n    h5 "E"\n',
  'component A:\n  view:\n    h6 "F"\n',
  'component A:\n  view:\n    h7 "G"\n',
  'component A:\n  view:\n    h2 role="note"\n',
  'component A:\n  view:\n    h3 aria-level=4\n',
  'component A:\n  view:\n    h5 id="x" aria-level=1 role="title"\n',
  'component A:\n  view:\n    h3 role="heading" aria-level=3\n',
  'component A:\n  view:\n    h1:\n      :hover:\n        color="#fff"\n      text "T"\n',
  'component A:\n  view:\n    if first:\n      text 1\n    elif second:\n      text 2\n',
  'component A:\n  view:\n    if first:\n      text 1\n    elif second:\n      text 2\n    else:\n      text 3\n',
  'component A:\n  view:\n    if a:\n      div\n    elif b:\n      div\n    elif c:\n      div\n    else:\n      div\n    text "after"\n',
  'component A:\n  view:\n    column:\n      if a:\n        text a\n      elif b:\n        text b\n      else:\n        text c\n',
  'component A:\n  view:\n    if a:\n      if b:\n        text b\n      elif c:\n        text c\n    elif d:\n      text d\n    else:\n      div\n',
  'component A:\n  view:\n    if a:\n      div\n    elif b:\n      div\n    else if c:\n      div\n',
  'component A:\n  state saved = [] persist\n',
  'component A:\n  state persona = "ada" persist\n',
  'component A:\n  state count: number = 3 persist\n',
  'component A:\n  state a = 0 persist\n  state b = 1\n  state c = 2 persist\n',
  'component A:\n  /- state disabled = true persist\n  state live = false persist\n',
  'component A:\n  derive x = some(2) persist\n',
  'component A:\n  state x = 1\n  derive y = x persist\n',
  'component Foo:\n  view:\n    h1 "Title"\n',
  'component A:\n  action go:\n    if ok:\n      write notes.remove(1)\n',
  'component A:\n  action go:\n    if ok:\n      write result = notes.put(1)\n    else:\n      write notes.remove(2)\n',
  'component A:\n  action go:\n    if ok:\n      let x = 2\n      write notes.put(x)\n      write notes.add(3)\n    write notes.remove(1)\n',
  'component A:\n  action go:\n    if ok:\n      write notes.set(key, title="hi")\n    elif good:\n      write notes.remove(key)\n    else:\n      write status = notes.put(1)\n',
  'component A:\n  action go:\n    match x:\n      some(v):\n        write notes.put(v)\n      none:\n        write notes.remove(1)\n',
  'component A:\n  action go:\n    match x:\n      none:\n        write notes.remove(1)\n      some(y):\n        if ok:\n          write notes.put(y)\n',
  'component A:\n  action go:\n    if ok:\n      match x:\n        some(y):\n          write notes.put(y)\n        none:\n          write notes.remove(2)\n',
  'component A:\n  action go:\n    match x:\n      Added(y):\n        write notes.add(y)\n      Removed(y):\n        write notes.remove(y)\n',
  'component A:\n  action go:\n    if ok:\n      write notes.wrong(1)\n',
  'component A:\n  action go:\n    if ok:\n      write result = notes.add(1)\n      /- write notes.remove(3)\n      write other.remove(1)\n',
  'component A:\n  action go:\n    /- if ok:\n      write notes.add(1)\n    write notes.remove(2)\n',
  'component A:\n  action go:\n    if ok:\n      write notes.add(1)\n    /- else:\n      write notes.put(3)\n    write notes.remove(2)\n',
  'component A:\n  action go:\n    if ok:\n      send target = someFn(1)\n      write notes.remove(3)\n',
  'component A:\n  action go:\n    if ok:\n      write notes.add(Note(title=draft))\n',
  'component A:\n  action go:\n    if ok:\n      write notes.put(title.length())\n',
  'component A:\n  action go:\n    if ok:\n      write notes.put(length(title))\n',
  'component A:\n  action go:\n    if ok:\n      write notes.put\n\n',
  'component A:\n  action go:\n    match x:\n      case Added(y):\n        write notes.add(y)\n      case _:\n        write notes.remove(1)\n',
  'component A:\n  view:\n    div width=8px\n',
  'component A:\n  view:\n    div height=50%\n',
  'component A:\n  view:\n    match value:\n      some(x):\n        text x\n      none:\n        text "no"\n',
  'component A:\n  view:\n    match value:\n      none:\n        text "none"\n      some(y):\n        text y\n        div\n',
  'component A:\n  view:\n    match value:\n      case some(z):\n        text z\n',
  'component A:\n  view:\n    match value:\n      some(x):\n      none:\n        text 0\n',
  'component A:\n  view:\n    match value:\n      some(x):\n        match x:\n          some(y):\n            text y\n          none:\n            text "empty"\n    text "after"\n',
  'component A:\n  view:\n    match o:\n      some(v):\n        button:\n          :hover:\n            width=1\n          text v\n      none:\n        text "none"\n',
  'component A:\n  view:\n    column:\n      match o:\n        some(x):\n          text x\n        none:\n          div\n      text "next"\n',
  'component A:\n  view:\n    match o:\n      none:\n        text 0\n',
  'component A:\n  view:\n    match o:\n',
  'component A:\n  view:\n    match o:\n      some(x):\n        text x\n      some(y):\n        text y\n',
  'component A:\n  view:\n    match o:\n      none:\n        div\n      none:\n        div\n',
  'component A:\n  view:\n    match o:\n      some(x) => text x\n',
  'component A:\n  view:\n    match o:\n      none => div\n',
  'component A:\n  view:\n    match o:\n      some(x:\n        text x\n',
  'component A:\n  view:\n    match o:\n      some():\n        div\n',
  'component A:\n  view:\n    match o:\n      some z:\n        div\n',
  'component A:\n  view:\n    match state:\n      div\n',
  'component A:\n  view:\n    match o { case some(x) => x }\n',
  'component A:\n  view:\n    match tag:\n      Item(x):\n        text x\n      Other:\n        div\n',
  'component A:\n  view:\n    match tag:\n      case Item(a,b):\n        text a\n        text b\n      case _:\n        div\n',
  'component A:\n  view:\n    match tag:\n      Status.Busy:\n        div\n      Status.Done(v):\n        text v\n',
  'component A:\n  view:\n    match tag:\n      "large" | "small":\n        div\n      _:\n        text "other"\n',
  'component A:\n  view:\n    match tag:\n      Left(x):\n        text x\n      /- Right(y):\n        text y\n      _:\n        div\n',
  'component A:\n  view:\n    match tag:\n      Item(x):\n        text x\n      Next(y):\n        match y:\n          some(v):\n            text v\n',
  'component A:\n  view:\n    match tag:\n      _:\n        div\n    text "later"\n',
  'component A:\n  view:\n    match tag:\n      Foo(x) => text x\n',
  'component A:\n  view:\n    button:\n      :active:\n        scale=0.8\n',
  'component A:\n  view:\n    button:\n      :hover:\n        height=4 width=8\n      testId="next"\n      text "child"\n',
  'component A:\n  view:\n    input:\n      ::placeholder:\n        color="#eee"\n',
  'component A:\n  view:\n    input:\n      :active::slider-thumb:\n        color="#f00"\n',
  'component A:\n  view:\n    input:\n      :hover::slider-thumb:\n        width=10\n      ::slider-track:\n        height=1\n',
  'component A:\n  view:\n    button width=1:\n      :active:\n        width=2\n        height=3\n      :checked:\n        width=3\n',
  'component A:\n  view:\n    button:\n      :focus-visible:\n        margin=-8\n      :disabled:\n        opacity=0.1\n',
  'component A:\n  view:\n    button:\n      :active:\n        /- opacity=0.5\n        width=4\n',
  'component A:\n  view:\n    button:\n      :active:\n        scale=1\n      :active:\n        scale=2\n',
  'component A:\n  view:\n    button:\n      :hover:active:\n        width=1\n',
  'component A:\n  view:\n    button:\n      :focus:\n        height=2\n',
  'component A:\n  view:\n    button:\n      :hover:\n',
  'component A:\n  view:\n    button:\n      :hover:\n        :active:\n          width=1\n',
  'component A:\n  view:\n    button:\n      :active:\n        text "no child"\n',
  'component A:\n  view:\n    input:\n      ::before:\n        height=1\n',
  'component A:\n  view:\n    input:\n      ::bad:\n        height=1\n',
  'component A:\n  view:\n    input:\n      ::placeholder:\n',
  'component A:\n  view:\n    input:\n      :disabled::slider-thumb:\n        height=1\n',
  'component A:\n  view:\n    input:\n      ::placeholder:\n        width=2\n      ::placeholder:\n        width=1\n',
  'component A:\n  view:\n    button:\n      :active:\n        width=1 width=2\n',
  'component A:\n  view:\n    button:\n      width=1 width=2\n',
  'component A:\n  view:\n    button width=1:\n      width=2\n',
  'component A:\n  view:\n    button autofocus autofocus\n',
  'component A:\n  view:\n    button:\n      width=1 "bad"\n',
  'component A:\n  view:\n    button():\n      width=3\n      :disabled:\n        width=2\n',
  'component A:\n  view:\n    button:\n      height=3\n      width=5\n      text "OK"\n',
  'collection notes: Note key id origin:\n  order (id)\n',
  'collection notes: Note key id origin\n  order (title desc)\n  partition account keep-sealed\n',
  'collection notes: Note:\n  key id\n  order (title asc)\n',
  'collection notes: Note key id origin:\n',
  'collection notes: Note key id from feed():\n  order served\n  title from "/text"\n',
  'collection notes: Note key (id, tag) from feed():\n  order (id, tag)\n',
  'collection notes: Note key id from feed(1):\n  order (id)\n',
  'collection notes: Note key id origin:\n  order (id)\ncomponent A:\n  action clear:\n    write notes.remove(1)\n  view:\n    for n in notes:\n      text n.title\n',
  'component A:\n  view:\n    for n in notes:\n      text n.title\ncollection notes: Note key id origin:\n  order (id)\n',
  'collection notes: Note key (id, tag) from feed():\n  order (id, tag)\ncomponent A:\n  view:\n    for n in notes:\n      text n.title\n',
  'collection notes: Note key id origin:\n  order (id)\ncomponent A:\n  view:\n    for n in notes key=n.title:\n      text n.title\n',
  '/- collection notes: Note key id origin:\n  order (id)\ncollection notes: Note key id origin:\n',
  'collection notes: Note key id origin:\ncollection notes: Note key id origin:\n',
  'collection notes: Note key id origin:\n  order (id down)\n',
  'collection notes: Note key id from feed():\n',
  'collection notes: Note key id origin:\n  order served\n',
  'collection notes: Note key (id, tag) origin:\n',
  'collection notes: Note key id:\n',
  'collection notes: Note key id origin:\n  partition user ignore\n',
  'collection notes: Note key id from feed():\n  title from "/text"\n',
  'component A:\n  action go:\n    /- write notes.remove(1)\n',
  'component A:\n  action go:\n    /- hide(1)\n    show(2)\n',
  'component A:\n  action go:\n    write notes.remove(1)\n',
  'component A:\n  action go:\n    write result = notes.add(1)\n',
  'component A:\n  action go:\n    write status = notes.put(value)\n    write notes.remove(key)\n',
  'component A:\n  action go:\n    write notes.set(key, title="hi")\n',
  'component A:\n  action go:\n    write notes.add(Note(title=draft))\n',
  'component A:\n  action go:\n    /- write notes.put(1)\n    write notes.remove(2)\n',
  'component A:\n  action go:\n    write notes.add(1)\n  action reset:\n    write other.remove(9)\n',
  'component A:\n  action go:\n    write notes.wrong(1)\n',
  'component A:\n  action go:\n    write notes.put\n',
  'component A:\n  action go:\n    write done = notes remove(1)\n',
  'component A:\n  action go:\n    write done = 1\n',
  'component A:\n  action go:\n    write done = notes.add(1) then show()\n',
  'component A:\n  action go:\n    write notes.remove(1)\n      else failed()\n',
  'component A:\n  action go:\n    write notes.set(key, title: "hi")\n',
  'component A:\n  view:\n    a\n',
  'component A:\n  view:\n    a()\n',
  'component A:\n  view:\n    a href="dest"\n',
  'component A:\n  view:\n    a "hello"\n',
  'component A:\n  view:\n    a:\n      text "hello"\n',
  'component A:\n  view:\n    img\n    div\n    button\n',
  'component A:\n  task ticker mount:\n    every(1000, tick)\n',
  'component A:\n  task ticker mount:\n    every(1.5s, tick)\n  task first mount:\n    after(150ms, show)\n',
  'component A:\n  task frameClock mount:\n    every(frame, tick)\n',
  'component A:\n  task watch key=value:\n    change(tick)\n',
  'component A:\n  task ticker when ready key=value:\n    every(step, tick, immediate=true, repeat=3)\n',
  'component A:\n  task ticker when true:\n    after(50, done, delay=1)\n',
  'component A:\n  /- task gone mount:\n    every(10, tick)\n  task live mount:\n    after(5, done)\n',
  'component A:\n  task ticker:\n    every(1, tick)\n',
  'component A:\n  task ticker mount:\n',
  'component A:\n  task ticker mount:\n    every(1, tick)\n    after(2, done)\n',
  'component A:\n  task ticker mount:\n    after(frame, tick)\n',
  'component A:\n  task ticker mount:\n    every(1px, tick)\n',
  'component A:\n  task ticker mount:\n    later(1, tick)\n',
  'component A:\n  task ticker mount:\n    every(1 tick)\n',
  'component A:\n  task ticker mount:\n    every(1, 2)\n',
  'component A:\n  task ticker mount { every(10, tick) }\n',
  'component A:\n  /- view:\n    div margin=\n  view:\n    div\n',
  'component A:\n  /- provide:\n    x =\n  /- slot\n  view:\n    div\n',
  'component A:\n  /- view:\n    div margin-bottom=-3\n  view:\n    text margin-top=7 "ok"\n',
  '/- component A:\n  view:\n    text margin=0 margin-bottom=4 "skip"\n',
  'component A:\n  props:\n  view:\n    div\n',
  'component A:\n  props x: number\n',
  'component A:\n  inject:\n  provide:\n',
  'component A:\n  provide { x=3 }\n',
  'component A:\n  view:\n    text testId="name" "Hi"\n',
  'component A:\n  view:\n    text testId="name" greeting user.name\n',
  'component A:\n  view:\n    text "one" x=2 "three" y=4\n',
  'component A:\n  view:\n    input type="checkbox" switch\n',
  'component A:\n  view:\n    input autofocus\n',
  'component A:\n  view:\n    input autofocus=true\n',
  'component A:\n  view:\n    iframe apple.allowsBackForwardNavigationGestures = true\n',
  'component A:\n  view:\n    iframe\n      apple.foo="β" apple.bar=1\n',
  'component A:\n  view:\n    div margin=-8 margin-top=-0.5 margin-bottom="auto"\n',
  'component A:\n  view:\n    div margin-top=(open ? -14.5 : "auto")\n',
  'component A:\n  view:\n    div margin-top=-8px\n',
  'component A:\n  view:\n    div margin=3foo\n',
  'component A:\r\n  view:\r\n    div margin="β" margin-bottom=1\r\n',
  'component A:\n  view:\n    div margin=(\n      2 + 3\n    )\n',
  '/- component A:\n  view:\n    div margin=4\ncomponent B:\n  view:\n    div margin=1\n',
  'component A:\n  view:\n    if true:\n      div\n    else if false:\n      div\n',
  'fn bad(x: number): number = x\n',
  'fn bad -> number = 1\n',
  'fn bad(x) -> number = 1\n',
  'fn bad(x: number -> number = 1\n',
  'fn bad(x: number, x: number) -> number = 1\n',
  'fn bad() number = 1\n',
  'fn bad() -> number { 1 }\n',
  'fn bad() -> number:\n',
  'fn bad() -> number 1\n',
  'fn bad() -> number =\n',
  'fn 1() -> number = 1\n',
  'fn bad(1: number) -> number = 1\n',
  'component A:\n  action 1:\n    let x = 1\n',
  'component A:\n  action go(x, x):\n    let x = 1\n',
  'component A:\n  action go() writes count:\n    let x = 1\n',
  'component A:\n  action go(x y):\n    let x = 1\n',
  'style Photo:\n  -exact-layout-transition="300ms ease"\n',
  'style Card:\n  border-radius=16 padding=16 gap=10\n  background-color="blue"\n',
  'style Card:\n  opacity=0.25 visible=true\n  top=-0.5 left=-0\n',
  'style Card:\n  animation-timeline=Scroll\n  animationTimeline=Pop\n',
  'style Card:\n  a=1; b=2\n',
  'style Card:\n  /- x=1 y=2\n  x=3\n',
  '/- style Card:\n  x=1\nstyle Card:\n  x=2\n',
  'style A:\nstyle B:\n  x=1\n',
  'style A:\n  x=1\nstyle A:\n  x=2\n',
  'style Card:\n  width=3px\n',
  'style Card:\n  width=3unknown\n',
  'style Card:\n  color=broken\n',
  'style Card:\n  color=rgb(1,2,3)\n',
  'style Card:\n  color: "red"\n',
  'style Card:\n  color\n',
  'style A:\n  x=1 y=2 x=3\n',
  'style A:\n  x=1\n  x=2\n  y=broken\n',
  'style Card:\n  /- x=broken\n  x=1\n',
  'style 9:\n  x=2\n',
  'style A { x=2 }\n',
  'keyframes Rise:\n  from opacity=0\n  12.5%, to opacity=1 scale=-0.5\n',
  'keyframes Pulse:\n  from, TO color="blue"\n  50% x=-0.25\n',
  'keyframes Zoom:\n  20%, 30% rotate="-2deg"\n  100% scale=0.25\n',
  'keyframes A:\n  from\nkeyframes B:\n  to x=4\n',
  '/- keyframes Discard:\n  from x=1\nkeyframes Discard:\n  to x=-8\n',
  'keyframes A:\n  from color=rgb(1,2,3)\n',
  'keyframes A:\n  from width=2px\n',
  'keyframes A:\n  from width=2unknown\n',
  'keyframes A:\n  from x=1 x=2\n',
  'keyframes A:\n  to x=foo\n',
  'keyframes A:\n  from x\n',
  'keyframes A:\n  101% x=5\n',
  'keyframes A:\n  wrong x=1\n',
  'keyframes A:\n  to x=1\nkeyframes A:\n  to x=2\n',
  'keyframes A:\n',
  'keyframes 9:\n  from x=2\n',
  'source read() -> string:\n  url "items"\n',
  'source read(id: string, page: number) -> Item[]:\n  url "items"\n  header "Accept" "text/plain"\n  max-pages - 02\n',
  'source item() as shape Item:\n  /- header "removed"\n  method GET\n',
  'source read() as remote X3RS:\n  url "items"\n',
  'source remotePage() as remote Wrong:\n  url "items"\n',
  'source read() -> string:\n  url "test"\nsource read() -> number:\n  url "oops"\n',
  'source read(x: string, x: number) -> Item:\n  url "test"\n',
  'source read() -> Item:\n  url "test"\ncomponent App:\n  resource r = read()\n  view:\n    div\n',
  'component App:\n  resource r = read("x")\n  view:\n    div\nsource read(x: string) -> Item:\n  url "path"\n',
  'source read() -> string:\n  url = "test"\n',
  'source read() -> string:\n',
  'source items() -> number:\n  max-pages 0.50\n  format JSON\n  text "ß"\n',
  '/- source read() -> string:\n  url "test"\nsource read() -> number:\n  url "real"\n',
  'routes nav:\n  tab home "/"\n  notfound\n',
  'routes nav\n  a "/a"\n    b "/b" split modalOnCompact Child\n  c "/c"\n',
  'routes nav:\n  home "/home"\n  redirect "/old" -> home status=301\n',
  'routes nav:\n  redirect "/old/:id: int" -> newer\n',
  'routes nav:\n  post "/post/:id: uint" ?show:bool=true & count:int=-5\n',
  'routes nav:\n  post "/post/:kind: Color/:id: string" ?order:Sort identity=Asc\n',
  'routes nav:\n  post "/post" ?sort="ascending"\n    ?num:int=2\n',
  'routes nav:\n  home "/" Home\n    when active else redirect login\n  login "/login"\n',
  'routes nav title="bar":\n  home "/" name="Home"\n',
  'routes nav:\n  home "/" split split\n',
  'routes nav:\n  redirect "/old" home\n',
  'routes nav:\n  home "a" modal fullscreen\n',
  'routes nav:\n  broken\n',
  'routes nav:\n  a "/"\nroutes other:\n  b "/b"\n',
  '/- routes nav:\n  a "/"\nroutes other:\n  b "/b"\n',
  'routes nav:\n  post "/post/:id: "\n',
  'component Foo:\n  view:\n    if true:\n      div\n',
  'component App:\n  view:\n    if flag:\n      text "yes"\n    else:\n      text "no"\n',
  'component App:\n  view:\n    for row in rows key=row.id:\n      text row.name\n',
  'component App:\n  view:\n    for row, i in rows key=row.id:\n      text i\n',
  'component App:\n  view:\n    text "hi"\n      color="red"\n      opacity=0.5\n',
  'component App:\n  state items: string[8] = []\n',
  'component App:\n  derive n = match some(1) { case some(i) => i, case none => 0 }\n',
  'component App:\n  mutation saved as shape bool\n  action go:\n    send saved = save()\n',
  'component App:\n  mutation result as shape string queue\n',
  'component App:\n  mutation result as shape string parallel refreshes a, b then done\n',
  'component App:\n  mutation result as remote X3RS\n',
  'component App:\n  mutation result\n',
  'component App:\n  /- mutation saved as shape bool\n  mutation next as shape R\n',
  'type Empty = {}\n',
  'type User = {name: string, age: number}\n',
  'type User = {id: Id<User, number>; tags: string[]; active: bool?}\n',
  'type User = {\n  name: string\n  age: number\n}\n',
  'type User = {/- ignored: number, name: string}\n',
  'type User = {name: string, name: string}\n',
  'type User = {age: number name: string}\n',
  'type User = {age number}\n',
  'type User = {age: list<number>}\n',
  'type User = {age: number}\nfn name(x: User) -> number = x.age\n',
  'enum Flag = On | Off\n',
  'enum Fruit = Apple | Pear(size: number) | Banana\n',
  'enum Either = Left(v: string) | Right(v: number)\n',
  'enum Choice = A(x: number, y: string) | B\n',
  'enum Choice = A(x: number, x: string) | B\n',
  'enum Choice = A | A\n',
  'enum Choice = A | second\n',
  'enum Choice =\n  A\n  B(title: string)\n',
  'enum Choice =\n  | One\n  /- Two\n  | Three\n',
  '/- enum Choice = A | B\ntype Name = {value: string}\n',
  'component App:\n  view:\n    text s.unknown()\n',
  'fn bad(x: number) -> number = x +\n',
  'component Item(title: string):\n  view:\n    text title\n',
  'component Item(title: string, count: number,):\n  view:\n    column:\n      text title\n      text count\n',
  'component Item:\n  props:\n    title: string\n  view:\n    text title\n',
  'component Item(id: Id<User, number>):\n  props:\n    title: string\n    labels: string[]\n  view:\n    text title\n',
  'component Item:\n  inject:\n    key: string\n  view:\n    text key\n',
  'component App:\n  provide:\n    key = "a"\n    another\n  view:\n    Item()\n',
  'component App:\n  /- props:\n    title: string\n  props:\n    age: number\n  view:\n    text age\n',
  'component App:\n  view:\n    Item(title="hello")\ncomponent Item(title: string):\n  view:\n    text title\n',
  'size 1200x800\nat "/"\nepoch now\nlocale "fr"\ntime-zone "UTC"\n',
  'before data\nfresh\nseed 0\n',
  'seed 1\nseed 2\n',
  'size 1200x800\nsize 300x200\n',
  'fresh\n/- fresh\n',
  'prefer x a\nprefer y b\n',
  'prefer x a\nprefer x b\n',
  'prefer midi in "keys"\n',
  'answer fetch "a" with 200\nanswer fetch "a" method GET with 200\n',
  'answer fetch "a" method PUT with 200\nanswer fetch "a" method PUT with 200\n',
  'answer fetch "a" with 200\nfail fetch "a"\n',
  'fail fetch "a"\nfail fetch "b"\n',
  'fail call "a" as unavailable times 1\nfail call "a" as unavailable times 1\n',
  'fail call "a" as unavailable times 1\nfail call "b" as unavailable times 1\n',
  'seed -1\n',
  'epoch "invalid"\n',
  'component A:\n  view:\n    div\ncomponent A:\n  view:\n    div\n',
  'component A:\n  /- view:\n    text "disabled"\n  view:\n    div\n',
  'component A:\n  /- state first = length(s)\n  state second = s.length\n',
  'fn count(s: string) -> number = s.length\n',
  'fn count(s: string) -> number = length(s)\n',
  'fn count(s: string) -> number = length("abc")\n',
  'fn count(s: string) -> number = length(s)\nfn length(s: string) -> number = 1\n',
  'fn count(s: string) -> number = s.length\nfn length(s: string) -> number = 1\n',
  'fn trim(s: string) -> string = s.trim()\n',
  'fn name(s: string) -> string = s.trim()\n',
  'fn name(s: string) -> string = trim(s)\n',
  'fn name(s: string) -> string = includes(s, "x")\n',
  'fn count(s: list<string>) -> number = length(s)\n',
  'fn count(s: list<string>) -> number = s.length\nfn length(s: string) -> number = 1\n',
  'component App:\n  derive n = s.length\n  view:\n    text s.trim()\n',
  'component App:\n  action clear:\n    value = value.trim()\n',
  'component App:\n  derive n = s.length\n  action length:\n    n = 0\n',
  'component App:\n  derive n = length(s)\n  action length:\n    n = 0\n',
  'component App:\n  derive n = length(s)\n  /- action length:\n    n = 0\n',
  'component App:\n  state count = 0\n  action inc:\n    count = count + 1\n  view:\n    text count\n',
  'component App:\n  state count: number = 0\n  derive double = count * 2\n  view:\n    text double\n',
  'component App:\n  action update(x: number):\n    let y = x + 1\n    count = y\n',
  'component App:\n  action init:\n    focus("field")\n',
  'component App:\n  action inc:\n    if true:\n      count = 1\n    else:\n      count = 2\n',
  'component Box:\n  slot\n  view:\n    children\n',
  'component App:\n  action inc:\n    /- count = 1\n    count = 2\n',
  'fn one() -> number = 1\n',
  'fn mul(x: number, y: number) -> number = x * y\n',
  'fn optional(x: number?) -> number? = x\n',
  'fn generic(x: list<string>) -> string[] = x\n',
  'fn id(x: Id<Foo, number>) -> Id<Foo, number> = x\n',
  'fn shapeName() -> enum<"cat", "dog"> = "cat"\n',
  'fn age(x: number) -> number:\n  let y = x + 1\n  y + 2\n',
  'fn plus(x: number) -> number =\n  x + 2\n',
  'fn yes() -> bool = true\ncomponent App:\n  view:\n    text "ok"\n',
  'component App:\n  view:\n    div\n',
  'component App:\n  view:\n    text "hi"\n',
  'component App:\n  view:\n    text("Hello")\n',
  'component MyView:\n  view:\n    column:\n      text "a"\n      text "b"\n',
  'component Page:\n  view:\n    button("OK")\n',
  'component A:\n  view:\n    Child()\ncomponent Child:\n  view:\n    empty\n',
  'component A:\n  view:\n    Child(foo=1, bar)\n',
  'component A:\n  view:\n    children\n',
  'component A:\n  view:\n    div width=40 height=8\n',
  'component A:\n  view:\n    div width=-40 height=-0.5\n',
  'component A:\n  view:\n    div(width=- 1)\n',
  'component A:\n  view:\n    div(width=-x)\n',
  'component A:\n  view:\n    div(width=-(1 + 2))\n',
  'component A:\n  view:\n    div(width=-8 + a)\n',
  'component A:\n  view:\n    div(width=-0)\n',
  'component A:\n  view:\n    div(width=3 + 4)\n',
  'component A:\n  view:\n    text 3 + 4\n',
  'component A:\n  view:\n    text "héllø"\n',
  'component Empty:\n  view:\n',
  'component A:\n  view:\n    img("x")\n',
  'component A:\n  view:\n    a("home")\n',
  'component A:\n  view:\n    text [1, 2, 3]\n',
  "", ";\n", "# a comment\n", 'sound "one.wav"\n', 'font "A" = "face.ttf"\n',
  'use A, B as C from "./module.contract"\n', 'use {A, B as C} from "pkg"\n',
  'use {/- A, B as C} from "pkg"\n', 'use {} from "pkg"\n', 'use A from "./wrong.js"\n',
  'use foo from x', 'use A', 'use {A from "missing"', 'use A as 9',
  "timeline tick", "timeline tick\ntimeline tick", "/- timeline demo\ntimeline demo\n",
  'test "MIDI"\n  tap midi "keys" 90 00 08\n  expect midi sent "synth" 90 00 08 at 0.5\n',
  'sound', 'font "A"', 'test "x"\n  bad', "shape Abc", "bogus", "enum Old", 'sound "unclosed',
  'timeline 7', 'sound "a" junk', "/- sound \"silent\"\nsound \"loud\"\n",
]
for(const body of [
  "api.list(1, count=2) as shape Item[]", "read(x) with lang, time as shape Item",
  "load() as shape Item transient", "load() as shape Item else fetch(x) keep when ready",
  "get(item.id) for item in rows key=item.id as shape Item", "load() as shape Item keep when ready",
  "load() as shape Item\\n  resource other = fetch(8) as shape Page else empty()",
  "list() pages cursor:string next p => p.next limit 3 as shape Page",
  "list() pages cursor:string next (p,prev) => p.next limit 4 as shape Page",
  "load()", "api.list(1, count=2)", "read(x) with lang, time", "read() with lang when visible",
  "load() as shape Item", "load() as shape Item[] else empty()", "load() else fetch(x)",
  "load() transient", "load() keep when ready", "read() when ready as shape Item keep",
  "get(item.id) for item in rows key=item.id", "get(item) for item in rows when test",
  "load() for item in rows with lang", "load() else 1", "load", "load(1", "load() as shape string[]",
  "list() pages cursor:string next p => p.next limit 3",
  "list() pages cursor:string next (p,prev) => p.next limit 4",
  "list() pages cursor:string next p => p.next limit 0",
  "list() pages cursor:string next p => p.next limit 3 keep",
  "load() with x, y as shape Item else another(x) keep when ready",
  "load()\n  resource other = fetch(8) as shape Page else empty()",
]) cases.push("component App:\n  resource result = "+body+"\n  view:\n    div\n")
for (let n=0;n<40;n++) {
  cases.push('use T'+n+' as Alias from "./x'+n+'.contract"\ntimeline t'+n+'\nsound "x'+n+'.wav"\n')
  cases.push('timeline t'+n+'\ntimeline t'+n+'\n')
}
for (const input of [
  'always "constants":\n  expect state flag == false\n  expect state v in none some "x" -0 true []',
  'always "range":\n  expect state n <= -3.25\n  expect state m >= -0\n  expect state v stays []',
  'after "tick" "deltas":\n  expect state n == old\n  expect state s == not old\n  expect state k == old - -0.5',
  'after clock "tick":\n  command send -1.5 "X" true none []\n  only writes a b\n  writes none',
  'always "calls":\n  expect foo(n)\n  expect bar(n) == n',
  'after "x" "expr":\n  expect old(n) + 1 == n\n  expect state b whole\n  expect foo(n)',
  'never refuses "bare":',
  'always "wrong":\n  expect old(old(n))',
  'always "wrong":\n  expect old()',
  'always "bare name":\n  expect old == n',
  'always "wrong":\n  expect foo(old(n))',
  'always "wrong":\n  expect state n == old + 1',
  'always "wrong":\n  expect state x == some',
  'always "wrong":\n  writes none',
  'always "wrong":\n  expect state n.other == 1',
  'after "x" "wrong":\n  expect state n stays 1',
  'after x "wrong":',
  'never fails "wrong":',
  'component A:\n  view:\n    div\nalways "misplaced":\n  expect state x whole\nnever refuses "two":',
  '/- always "drop":\n  expect state x whole\ncomponent A:\n  view:\n    div',
]) cases.push(input+"\n")
for (const input of [
  'theme:\n  red="#ff0000"\n  blue=("navy")',
  'theme:\n  name="one"\n  name="two"',
  'theme:\n  name="one"\ntheme:\n  other="two"',
  'theme:\n  name="one"\n/- theme:\n  other="two"',
  '/- theme:\n  off="grey"\ntheme:\n  on="pink"',
  'theme:\n  bad=(2)',
  'theme:\n  bad=foo(1)',
  'theme:\n  bad 2',
  'theme:',
  'theme abc',
  'color-profile --p3 src="x.icc" rendering-intent="relative-colorimetric"',
  'color-profile --a\ncolor-profile --b src="a"',
  'color-profile --a src="x"\ncolor-profile --a src="y"',
  'color-profile --a src="x"\n/- color-profile --a src="y"',
  'color-profile --x src="one" src="two"',
  'color-profile wrong src="x"',
  'color-profile --x src=foo(1)',
  'color-profile --x bad',
  'color-profile --x src: "url"',
]) cases.push(input+"\n")
for (const input of [
  'style A:\n  color="black"\nstyle B = A with:\n  width=42',
  'style Chip(active: bool, label: string):\n  color=(active ? "red" : "grey")\n  width=-4px height=2',
  'style Chip(active: bool):\n  /- color="red"\n  color=(active ? "blue" : "pink")',
  'style F():\n  color="red"; width=-0.5',
  'style Dial:\n  transition="slow"\n  when env.reducedMotion:\n    transition="none"',
  'style Dial:\n  /- when env.reducedMotion:\n    transition="none"\n  transition="slow"',
  'style Dial:\n  x=1\n  when env.reducedMotion:\n    x=2\n  y=3\n  when env.reducedMotion:\n    y=4',
  'style Dial:\n  when env.reducedMotion:\n    width=0',
  'style Dial:\n  height=1\n  @media (prefers-reduced-motion: reduce):\n    height=2',
  'style Dial:\n  when env.dark:\n    color="red"',
  'style F(a: bool):\n  bad: "css"',
  'style F(a: bool):\n  color="red" color="blue"',
  'style F(a):\n  color="red"',
  'style Missing = Base with:\n  color="red"',
]) cases.push(input+"\n")
for (const input of [
  'assert true',
  'assert 1 + 2 === 3',
  'assert x == 1\nassert f(2) === 3',
  'assert Point(x=7).x === 7',
  'assert "a" === "a"\nassert ok',
  '/- assert oldFlag\nassert newFlag',
  'assert 1 === 2 === 3',
  'assert 1 ===',
  'assert',
  'assert 1 2',
  'data count: number = 42',
  'data title: string from "./title.txt"',
  'data values: number[] = [1, 2, 3]\nassert count(values) === 3',
  'data a: number = -0.5\ndata b: string from "./b.txt"',
  'data a: number = 1\ndata a: number = 2',
  'data a: number = 1\n/- data a: number = 2',
  '/- data a: number = 1\ndata a: number = 2',
  'data a: string from name',
  'data a: string',
  'data a string = "value"',
  'data x: number = 3 2',
]) cases.push(input+"\n")
for(const line of [
  'home "/" render=build HomePage',
  'home "/" render=build HomePage title="Title"',
  'page "/page/:slug" render=build pages=articles.map(a => a.slug) ArticlePage',
  'home "/" render=build lower',
  'home "/" First render=build Second',
  'home "/" render=build (HomePage)',
  'home "/" render=build render=build',
]) cases.push("routes nav:\n  "+line+"\n")
// Select the full pinned Contract directory independently of the parser result.
const path=require("node:path")
// A guard expression error must survive a later missing redirect.
for(const expr of ['+','when','false +','==','-','@','foo(,','(x','(x +','x |>','"a" +','1 ..','true ==','x ?','', '()','not', 'flag &&', 'flag && )']) {
  for(const suffix of ['',' else redirect login',' xyz',' else',' else redirect']) {
    cases.push('routes nav:\n  home "/" Home\n    when '+expr+suffix+'\n  login "/login"\n')
  }
}
for(const body of ['div','text x','?','text ?','text unknown(1)','Item(title="hey")',
  'div margin=-2','text margin-top=4 value','column:\n      text x\n      text ?',
  'if enabled:\n      text x\n    else:\n      text y',
  'for row in rows key=row.id:\n      text row.id','@header:\n      div',
  'match value:\n      some(x):\n        text x\n      none:\n        text 0',
  'column:\n      /- div\n      text x','/- text value','empty','children']) {
  cases.push('component Card:\n  view:\n    div\n    /- '+body+'\n    text "after"\n')
  cases.push('component Card:\n  view:\n    /- '+body+'\n')
}
const contract=path.join(process.env.RUST_TREE,"contract")
const fixtures=fs.readdirSync(contract,{recursive:true}).filter(p=>p.endsWith(".contract"))
  .map(p=>path.join(contract,p)).sort()
assert.ok(fixtures.length>=210)
for(const file of fixtures) cases.push(fs.readFileSync(file,"utf8"))
console.log(fixtures.length,"pinned Contract files in source suite")
const outside=[]
for(const dir of ["android","apple","apps","diag","engine","explore-engine","host","js",
                  "loader","painted","semantics","session","trials","vector","web"]) {
  const base=path.join(process.env.RUST_TREE,dir)
  for(const entry of fs.readdirSync(base,{recursive:true})) {
    if(entry.endsWith(".contract")) outside.push(dir+"/"+entry)
  }
}
assert.ok(outside.length>=933)
const consumerStart=cases.length
for(const name of outside.sort()) cases.push(fs.readFileSync(path.join(process.env.RUST_TREE,name),"utf8"))
console.log(outside.length,"additional pinned files in Rust comparison")
const expected=execFileSync("./oracle", {input:cases.join("\0")+"\0", encoding:"utf8"}).trimEnd().split("\n")
assert.equal(expected.length,cases.length)
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("source_tests.wasm"))).exports
const heap=api.memory.grow(512)*65536
const trace=[]
function run(input,mode=0,expandedLoan=false) {
  const b=Buffer.from(input)
  let data=Buffer.from(api.memory.buffer)
  // Keep the original small capacities. Larger pinned files need
  // separate token, expression, text and destination storage.
  const small=[32768,4096,8192,4096,4096,4096,4096,
    140,384,384,384,128,1024,1024,384,256,384,1024,384,512,384,1024]
  const wide=[60000,...Array(6).fill(65536),...Array(15).fill(16384)]
  const large=[524288,...Array(6).fill(262144),...Array(15).fill(65536)]
  const widths=[8,4,4,4,8,4,8,4,4,4,4,4,1,1,4,1,4,1,4,1,4,1,1]
  function loan(off,start,count) {
    data.writeUInt32LE(heap+start,heap+off)
    data.writeUInt32LE(count,heap+off+4)
    return heap+off
  }
  loan(0,8192,b.length)
  loan(8,256,36)
  loan(16,4096,4096)
  let pos=73728
  const buffers=(b.length>3584?large:b.length>480||expandedLoan?wide:small).map((count,i)=>{
    const arg=loan(24+8*i,pos,count)
    pos+=widths[i]*count
    return arg
  })
  assert.ok(heap+pos<=data.length)
  assert.ok(b.length<=65536)
  data.fill(0xa5,heap+256,heap+256+36*4)
  data.fill(0x5a,heap+4096,heap+4096+4096)
  b.copy(data,heap+8192)
  assert.equal(api.laser_cs_probe_source(heap,mode,heap+8,heap+16,...buffers,heap+208),0,input.toString())
  data=Buffer.from(api.memory.buffer)
  const status=data.readUInt32LE(heap+208)
  const header=Buffer.alloc(8)
  header.writeUInt32LE(mode+(expandedLoan?0x80000000:0))
  header.writeUInt32LE(b.length,4)
  trace.push(header,b,Buffer.from(data.subarray(heap+208,heap+212)),
    Buffer.from(data.subarray(heap+256,heap+256+36*4)),
    Buffer.from(data.subarray(heap+4096,heap+4096+4096)))
  const s=new Uint32Array(api.memory.buffer,heap+256,36)
  const word=(i,n)=>data.toString("utf8",heap+4096+i,heap+4096+i+n)
  if(status===52) return [...s.slice(0,3)].join(" ")
  if(status===47) return s[0]+" "+word(0,s[1])
  if(status===46) return [...s.slice(2,s[0]),word(0,s[1])].join(" ")
  if(status===45) return [...Array.from({length:11},(_,i)=>word(i?s[i-1]:0,s[i]-(i?s[i-1]:0))),s[11],s[12]].join(" ")
  if(status===44) return [...s.slice(0,7),word(0,s[7]),word(s[7],s[8])].join(" ")
  if(status===43) return [...s.slice(0,9),s[9]?word(0,s[9]):"-",s[10]].join(" ")
  if(status===0) return [0,...[0,1,2,3,23,6,7,8,9,10,34,35,11,22,16,21,17,18,24,27,29,30,14,15,12,33,4,5,19,20].map(i=>s[i]),s[31]?word(0,s[31]):"-",s[32],s[25],s[28]?word(512,s[28]).replaceAll("\n","\\n"):"-"].join(" ")
  if(status===1) return [1,...s.slice(0,4),word(0,s[4]),word(s[4],s[5]).replaceAll("\n","\\n")].join(" ")
  return [status,s[0],s[1]].join(" ")
}
for(const [i,input] of cases.entries()) {
  const actual=run(input)
  assert.equal(actual,expected[i],input)
}
for(const name of ["apps/shop/app.contract","apps/shop/parts.contract","apps/shop/product.contract","apps/caltrain/widget.contract"]) {
  const i=outside.indexOf(name)
  assert.ok(i>=0)
  assert.match(expected[consumerStart+i],/^0 /,name)
}
assert.match(run(Buffer.from([0xff])),/^3 /)
assert.equal(run('component Foo:\n  view:\n    div\n'), "0 1 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 4163037119 0 0 1 0 0 0 0 - 0 0 -")
assert.equal(run('component Foo:\n  view:\n    match state:\n      div\n'), "1 4 7 10 47 syntax-expected a `match` case is `some(x)` or `none`, found `div`: `match` takes an option; to choose by a value, compare it: `if x == \"a\"` in a view or an action, `x == \"a\" ? a : b` in an expression")
assert.match(run('component Foo:\n  view:\n    @header:\n      text "Title"\n'),/^0 /)
for(const input of sections.slice(0,-1)) {
  const i=cases.indexOf(input)
  assert.ok(i>=0,input)
  assert.match(expected[i],/^0 /,input)
}
assert.match(run('timeline t',1),/^2 /)
assert.match(run('timeline t',2),/^2 /)
assert.match(run('timeline t',3),/^3 /)
for(let mode=23;mode<=28;mode++) assert.match(run('component A:\n  view:\n    div width=8px\n',mode),/^2 /)
// Exhaust the row loan on the first or second disabled input. The
// member rollback must preserve the allocation failure in either case.
for(const mode of [23,27]) assert.match(run('component A:\n  /- props:\n    prop0: string\n    prop1: string\n',mode),/^2 /)
assert.match(run("",29),/^2 /)
assert.match(run("",30),/^0 /)
console.log(cases.length,"Wasm source projections matched pinned Rust, 17 refusal and component checks passed")

const pageTrees=execFileSync("./oracle",["pages"],{input:pageResults.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(pageTrees.length,pageResults.length)
for(const [i,input] of pageResults.entries()) assert.equal(run(input,90),pageTrees[i],input)
console.log(pageResults.length,"page result expression trees matched Rust")
const fnTrees=execFileSync("./oracle",["function"],{input:fnResults.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(fnTrees.length,fnResults.length)
for(const [i,input] of fnResults.entries()) assert.equal(run(input,89),fnTrees[i],input)
console.log(fnResults.length,"indented function result trees matched Rust")
const recovery=[]
for(const bad of ['$', '!', '"\\q"', 'unknown $', 'component A:\n  view:\n    text "\\q"', 'component X:\n  state a = 1\n    bad\n   extra']) {
  for(const other of ['unknown', 'component App:\n  state a', 'enum Legacy', 'component One {}', 'component App:\n  view:\n    {line}'])
    recovery.push(bad+'\n'+other+'\n',other+'\n'+bad+'\n',other+'\n'+bad+'\n'+other+'\n')
}
for(const n of [1,2,10,19,20,21,24]) {
  recovery.push('$\n'.repeat(n)+'unknown\n','unknown\n'.repeat(n)+'$\n', 'enum Old\n'+'$\n'.repeat(n))
}
for (const body of invalidNodes) recovery.push('component A:\n  view:\n    '+body+'\nunknown\n')
for (const body of invalidStatements) recovery.push('component A:\n  action go:\n    '+body+'\nunknown\n')
const declFailures=['enum Broken', 'strange', 'shape Old', 'component One {}', 'component Two:\n  actions:',
   'enum Shade = "red" | "red"', 'component Three:\n  view {}', 'enum Missing = *"x" | *"y"']
for(const a of declFailures) {
  for(const b of declFailures)
    recovery.push(a+'\n'+b+'\n')
  recovery.push(a+'\ntimeline main\n'+a+'\ntimeline main\n')
  recovery.push(a+'\ncomponent Valid:\n  view:\n    div\n'+a+'\n')
}
for(const n of [1,2,3,7,18,19,20,21,32]) recovery.push('unknown\n'.repeat(n))
const memberFailures=['state', 'state x', 'derive = 1', 'derive missing', 'state x = 1 extra',
   'derive x = 1 persist','state ready =','action bad(', 'tool save reads', 'task job',
   'resource result', 'mutation save', 'sequence run', 'mutation save extra', 'derive total =']
for (const a of memberFailures) {
  for (const b of memberFailures) if(a!=='mutation save'||b!=='mutation save') recovery.push('component App:\n  '+a+'\n  '+b+'\n')
  for(const tail of ['  view {}\n', '  actions:\n', '  state y = 1\n  derive x\n', 'enum Old\n'])
    recovery.push('component App:\n  '+a+'\n'+tail)
}
for (const n of [18,19,20,21,24]) recovery.push('component App:\n'+'  state x\n'.repeat(n)+'enum Old\n')
for(const error of ['enum Bad', 'unknown', 'component One:\n  state a', 'shape Legacy']) {
  for(const body of ['text min(2, 3)', 'text map(rows, x => x)', 'text length(rows)', 'text filter(rows, x => x)']) {
    const file='component Good:\n  view:\n    '+body+'\n'
    recovery.push(file+error+'\n', error+'\n'+file)
  }
}
const ordered=execFileSync("./oracle",["diagnostics"],{input:recovery.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(ordered.length,recovery.length)
for(const [i,input] of recovery.entries()) assert.equal(run(input,80,true),ordered[i],input)
console.log(recovery.length,"ordered source diagnostic lists matched Rust")

const program='component App:\n  view:\n    Child()\ncomponent Child:\n  view:\n    column:\n      text "hey"\n'
for(const mode of [4,5,6,7,8]) assert.match(run(program,mode),/^42 /)
assert.match(run('component Foo:\n  view:\n    Foo()\n',4),/^4 /)
console.log("6 source-to-expansion checks passed")

const injectedLeaf='component Label:\n  inject:\n    title: string\n  view:\n    text title\n'
const injectedRoot='component App:\n  provide:\n    title = outer\n  view:\n    Box()\n'
const uses = [
  'component App:\n  provide:\n    title = "value"\n  view:\n    Label()\n'+injectedLeaf,
  injectedRoot+'component Box:\n  provide:\n    title = inner\n  view:\n    Label()\n'+injectedLeaf,
  injectedRoot+'component Box:\n  view:\n    Label()\n'+injectedLeaf,
  'component App:\n  provide:\n    title = outer\n  view:\n    Box():\n      Label()\ncomponent Box:\n  slot\n  provide:\n    title = inner\n  view:\n    children\n'+injectedLeaf,
  'component App:\n  view:\n    Box(name=thing)\ncomponent Box(name: string):\n  provide:\n    title = name\n  view:\n    Label()\n'+injectedLeaf,
  'component App:\n  view:\n    Item()\ncomponent Item(title: string = "fallback"):\n  view:\n    text title\n',
  'component App:\n  view:\n    Item(title="caller")\ncomponent Item(title: string = "fallback"):\n  view:\n    text title\n',
  'component App:\n  view:\n    Item(title="hello")\ncomponent Item(title: string):\n  view:\n    text title\n',
  'component App:\n  view:\n    Item(title=old)\ncomponent Item(title: string):\n  view:\n    text title\n',
  'component App:\n  view:\n    Item(title="blue")\ncomponent Item(title: string):\n  view:\n    div color=title\n',
  'component App:\n  view:\n    Item(label="hello")\ncomponent Item(label: string):\n  view:\n    text label.trim()\n',
  'component App:\n  view:\n    Item(label="abc")\ncomponent Item(label: string):\n  view:\n    text label + label\n',
  'component App:\n  view:\n    Item(title="hey")\ncomponent Item(title: string):\n  view:\n    Leaf(name=title)\ncomponent Leaf(name: string):\n  view:\n    text name\n',
  'component App:\n  view:\n    Item(title=none)\ncomponent Item(title: string?):\n  view:\n    text title\n',
]
const scopedUses=['title.map(x => title)', 'rows.map(title => title)', 'rows.map(x => x + title)',
  'rows.map((x, i) => title + i)', 'rows.map(name => name + title)',
  'rows.map(name => rows.map(name => name + title))',
  'rows.map(name => title + name) + title',
  'match title { case some(title) => title, case none => title }',
  'match title { case some(name) => name + title, case none => title }',
  'match title { case A(title) => title, case B => title }',
  'match title { case A(name) => name + title, case B => title }',
  'match title { case A(name, title) => name + title, case B => title }'
].flatMap(body=>['name','title','"literal"'].map(input=>'component App:\n  view:\n    Item(title='+input+')\ncomponent Item(title: string):\n  view:\n    text '+body+'\n'))
for(const value of ['rows.map(name => name)', 'rows.map(x => name)', 'name()', 'name + suffix',
  'match active { case some(name) => name, case none => missing }',
  'match active { case some(i) => name, case none => missing }',
  'match active { case A(name) => name, case B => missing }',
  'match active { case A(x) => x, case B => name }']) {
  for(const body of ['rows.map(name => name + title)', 'match active { case some(name) => name + title, case none => title }',
    'match active { case A(name) => name + title, case B => title }'])
    scopedUses.push('component App:\n  view:\n    Item(title='+value+')\ncomponent Item(title: string):\n  view:\n    text '+body+'\n')
}
for(const body of ['title + title', 'ready ? title : title', 'ready ? title : fallback',
  'ready ? title + title : fallback', 'ready && (title + title)', 'ready || title',
  'rows.map(x => title + title)', 'match active { case A(i) => title + title, case B => title }',
  'match active { case some(i) => title, case none => missing }',
  'match active { case some(i) => title + title, case none => missing }',
  'rows.map(name => title + title + name)', 'rows.map(x => rows.map(x => title + x))',
  'title + title + suffix + suffix'])
  scopedUses.push('component App:\n  view:\n    Item(title=name + suffix, suffix=label + gap)\ncomponent Item(title: string, suffix: string):\n  view:\n    text '+body+'\n')
for(const [mode,kind] of [[9,"full"],[10,"typed"]]) {
  const values=execFileSync("./oracle",[kind],{input:uses.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
  assert.equal(values.length,uses.length)
  for(const [i,input] of uses.entries()) assert.equal(run(input,mode),values[i],input)
}
for(const [mode,kind] of [[77,"full"],[78,"typed"]]) {
  const values=execFileSync("./oracle",[kind],{input:scopedUses.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
  assert.equal(values.length,scopedUses.length)
  for(const [i,input] of scopedUses.entries()) assert.equal(run(input,mode),values[i],input)
}
console.log(2*(uses.length+scopedUses.length),"expanded operand paths, spellings and spans matched Rust")

const refusals=[
  "component App:\n  view:\n    Label()\n    div\n"+injectedLeaf,
  "component App:\n  view:\n    Label()\n    Other()\ncomponent Label:\n  inject:\n    title: string\n    key: string\n  view:\n    text title\n",
  "component App:\n  view:\n    Label()\ncomponent Label(a: number):\n  inject:\n    title: string\n  view:\n    text title\n",
  "component App:\n  view:\n    Box():\n      Label()\ncomponent Box:\n  slot\n  provide:\n    title = inner\n  view:\n    children\n"+injectedLeaf,
  "component App:\n  view:\n    Card()\n    div\ncomponent Card(title: string):\n  view:\n    text title\n",
  "component App:\n  view:\n    Card()\n    Missing()\ncomponent Card(x: number, title: string, a: bool):\n  view:\n    text title\n",
  "component App:\n  view:\n    Card(x=1)\ncomponent Card(x: number, title: string, a: bool = true):\n  view:\n    text title\n",
  "component App:\n  view:\n    Card()\n    Card()\ncomponent Card(x: number = 8, y: number):\n  view:\n    text x + y\n",
  "component App:\n  view:\n    @header\n    @footer\n",
  "component App:\n  view:\n    Box():\n      @header:\n        Missing()\ncomponent Box:\n  slot\n  view:\n    @header\n    @header\n",
  "component App:\n  view:\n    children\n",
  "component App:\n  view:\n    Child():\n      div\n    text \"ok\"\ncomponent Child:\n  view:\n    div\n",
  "component App:\n  view:\n    Child():\n      Missing()\n    Missing()\ncomponent Child:\n  view:\n    children\n",
  'component App:\n  view:\n    Unknown()\n    div\n    Other()\n',
  'component App:\n  view:\n    App()\n',
  'component App:\n  view:\n    Child()\n    Missing()\ncomponent Child:\n  view:\n    App()\n',
  'component App:\n  view:\n    Child()\n    Child()\ncomponent Child:\n  view:\n    Unknown()\n',
]
const reports=execFileSync("./oracle",["errors"],{input:refusals.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(reports.length,refusals.length)
let checks=0
for(const [i,input] of refusals.entries()) {
  for(const [j,message] of reports[i].split("|").entries()) {
    assert.equal(run(input,11+j),message,input)
    checks++
  }
}
console.log(checks,"ordered expansion refusals matched Rust")

const programs=[]
for(let i=0;i<8;i++) programs.push(
  'component App:\n  action run(x'+i+': number):\n    let y = x'+i+'\n    save(y)\n  action save(y: number):\n    let x'+i+' = y\n    count = x'+i+'\n')
for(const [mode,kind] of [[20,"actions"],[21,"hygienic"]]) {
  const values=execFileSync("./oracle",[kind],{input:programs.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
  assert.equal(values.length,programs.length)
  for(const [i,input] of programs.entries()) assert.equal(run(input,mode),values[i],input)
}
console.log(2*programs.length,"expanded calls, parameters, locals and reads matched Rust")
const leaf='component Leaf:\n  view:\n    text "ok"\n'
const regionCases=[
  'component App:\n  view:\n    match chosen:\n      some(x):\n        if x:\n          Leaf()\n      none:\n        div\n',
  'component App:\n  view:\n    Choice(x=chosen)\ncomponent Choice(x: string?):\n  view:\n    match x:\n      some(x):\n        if x:\n          Leaf()\n      none:\n        if x:\n          div\n',
  'component App:\n  view:\n    Choice(x=user)\ncomponent Choice(x: string?):\n  view:\n    match x:\n      none:\n        div\n      some(user):\n        if x:\n          Leaf()\n',
  'component App:\n  view:\n    Choice()\ncomponent Choice:\n  view:\n    match active:\n      some(y):\n        match y:\n          some(z):\n            Leaf()\n          none:\n            div\n      none:\n        div\n',
  'component App:\n  view:\n    Rows(data=source)\ncomponent Rows(data: number[]):\n  view:\n    for row in data key=row.id:\n      if row:\n        Leaf()\n',
  'component App:\n  view:\n    Rows(data=source)\ncomponent Rows(data: number[]):\n  view:\n    for row, i in data key=row.id:\n      if i:\n        Leaf()\n',
  'component App:\n  view:\n    Rows(data=row)\ncomponent Rows(data: number[]):\n  view:\n    for row in data key=row.id:\n      if data:\n        Leaf()\n',
  'component App:\n  view:\n    Rows(data=source)\ncomponent Rows(data: number[]):\n  view:\n    for data in data key=data.id:\n      if data:\n        Leaf()\n',
  'component App:\n  view:\n    Rows(data=one)\n    Rows(data=two)\ncomponent Rows(data: number[]):\n  view:\n    for row in data key=row.id:\n      Leaf()\n',
  'component App:\n  view:\n    Rows(flag=ok)\ncomponent Rows(flag: bool):\n  view:\n    let show = flag\n    if show:\n      Leaf()\n',
  'component App:\n  view:\n    Rows(flag=show)\ncomponent Rows(flag: bool):\n  view:\n    let show = flag\n    if flag:\n      Leaf()\n',
  'component App:\n  view:\n    let active = ok\n    if active:\n      Leaf()\n',
  'component App:\n  view:\n    Rows(data=one)\ncomponent Rows(data: number[]):\n  view:\n    Leaf()\n    for row in data key=row.id:\n      let useIt = row\n      if useIt:\n        Leaf()\n',
  'component App:\n  view:\n    Rows(data=one)\ncomponent Rows(data: number[]):\n  view:\n    Box():\n      for row in data key=row.id:\n        if row:\n          Leaf()\ncomponent Box:\n  slot\n  view:\n    children\n',
  'component App:\n  view:\n    Box():\n      @header:\n        Leaf()\ncomponent Box(@header?: view):\n  view:\n    @header\n',
  'component App:\n  view:\n    Box():\n      @header:\n        Leaf()\ncomponent Box:\n  slot header\n  view:\n    @header\n',
  "component App:\n  view:\n    Block():\n      @header:\n        Leaf()\n      Leaf()\ncomponent Block:\n  slot\n  view:\n    children\n    @header\n",
  "component App:\n  view:\n    Block():\n      @header:\n        Leaf()\n      @header:\n        Leaf()\ncomponent Block:\n  slot\n  view:\n    @header\n    @header\n",
  "component App:\n  view:\n    Block():\n      @header:\n        Missing()\n      Leaf()\ncomponent Block:\n  slot\n  view:\n    children\n    @footer\n",
  "component App:\n  view:\n    Block():\n      @header:\n        Leaf()\ncomponent Block:\n  slot\n  view:\n    if gate:\n      @header\n    else:\n      @header\n",
  "component App:\n  view:\n    Block():\n      @header:\n        Leaf()\ncomponent Block:\n  slot\n  view:\n    Inner():\n      @top:\n        @header\ncomponent Inner:\n  slot\n  view:\n    @top\n",
  "component App:\n  view:\n    Block():\n      text \"child\"\ncomponent Block:\n  slot\n  view:\n    column:\n      children\n",
  "component App:\n  view:\n    Block():\n      Leaf()\n      Leaf()\ncomponent Block:\n  slot\n  view:\n    column:\n      children\n",
  "component App:\n  view:\n    Block()\ncomponent Block:\n  slot\n  view:\n    column:\n      children\n",
  "component App:\n  view:\n    Block():\n      Leaf()\ncomponent Block:\n  slot\n  view:\n    column:\n      children\n      children\n",
  "component App:\n  view:\n    Block():\n      Missing()\ncomponent Block:\n  slot\n  view:\n    div\n",
  "component App:\n  view:\n    Outer():\n      Leaf()\ncomponent Outer:\n  slot\n  view:\n    Block():\n      children\ncomponent Block:\n  slot\n  view:\n    column:\n      children\n",
  "component App:\n  view:\n    Outer(flag=enabled)\ncomponent Outer(flag: bool):\n  view:\n    Block():\n      if flag:\n        Leaf()\ncomponent Block:\n  slot\n  view:\n    column:\n      children\n",
  "component App:\n  view:\n    Block():\n      Leaf()\ncomponent Block:\n  slot\n  view:\n    if gate:\n      children\n    else:\n      children\n",
  'component App:\n  view:\n    if flag:\n      Leaf()\n',
  'component App:\n  view:\n    if flag:\n      Leaf()\n    else:\n      Leaf()\n',
  'component App:\n  view:\n    for row in rows key=row.id:\n      Leaf()\n',
  'component App:\n  view:\n    for row, i in rows key=row.id:\n      if enabled:\n        Leaf()\n',
  'component App:\n  view:\n    Block()\ncomponent Block:\n  view:\n    if flag:\n      for row in rows key=row.id:\n        Leaf()\n    else:\n      Leaf()\n',
  'component App:\n  view:\n    Block(show=enabled)\ncomponent Block(show: bool):\n  view:\n    if show:\n      Leaf()\n',
  'component App:\n  view:\n    column:\n      if first:\n        Leaf()\n      if second:\n        div\n      else:\n        Leaf()\n',
].map(body=>body+leaf)
for(const body of [
  'Item(x):\n        if x:\n          Leaf()\n      Other:\n        div',
  'case Item(a,b):\n        if b:\n          Leaf()\n      case _:\n        div',
  'Status.Busy:\n        div\n      Status.Done(v):\n        if v:\n          Leaf()',
  '"large" | "small":\n        Leaf()\n      _:\n        div',
  'Left(x):\n        Leaf()\n      Right(x):\n        Leaf()\n      _:\n        Leaf()',
  'Item(_):\n        Leaf()\n      Next(y):\n        match y:\n          some(v):\n            Leaf()\n          none:\n            div',
  'Item(x):\n        if x:\n          Leaf()\n      _:\n        if x:\n          Leaf()'
]) {
  const match='  view:\n    match tag:\n      '+body+'\n'
  regionCases.push('component App:\n'+match+leaf,
    'component App:\n  view:\n    Panel(tag=kind, x=outer)\ncomponent Panel(tag: string, x: bool):\n'+match+leaf)
}
const regions=execFileSync("./oracle",["regions"],{input:regionCases.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(regions.length,regionCases.length)
for(const [i,input] of regionCases.entries()) assert.equal(run(input,22),regions[i],input)
console.log(regions.length,"expanded region visits, operands and instances matched Rust")
const guardHead=expr=>'routes nav:\n  home "/" Home\n    when '+expr+' else redirect login\n  login "/login"\n'
const guardRoot='component App:\n  resource zed = fetch() as shape Item\n  resource alpha = fetch() as shape Item\n  derive first = zed\n  derive second = first && alpha\n  derive cycle = other\n  derive other = cycle || zed\n  view:\n    div\n'
const guards=['zed','first','second','cycle','other && alpha','missing','zed && zed',
  'zed.active && alpha.ok','enabled(alpha, zed)','alpha(zed)','flag ? second : alpha',
  '[zed,alpha].find(alpha => alpha)','items.find(zed => zed || alpha)',
  'items.find(alpha => items.find(alpha => alpha)) || zed','!zed','some(alpha)','true',
  'flag && !first || second','discarded','zed == alpha'].map(x=>guardHead(x)+guardRoot)
guards.push(guardHead('alpha'),guardHead('alpha')+'component App:\n  view:\n    div\n',
  guardHead('extra')+guardRoot+'component Elsewhere:\n  resource extra = fetch() as shape Item\n  view:\n    div\n')
const guardAnswers=execFileSync("./oracle",["guards"],{input:guards.join("\0")+"\0",encoding:"utf8"}).split("\n")
assert.equal(guardAnswers.pop(),"")
assert.equal(guardAnswers.length,guards.length)
for(const answer of guardAnswers) assert.match(answer,/^\d+ [a-z,]*$/)
for(const [i,input] of guards.entries()) assert.equal(run(input,31),guardAnswers[i],input)
for(const [i,mode] of [32,33,34,35,36,37].entries()) assert.equal(run(guards[2],mode).split(" ")[0],i===3||i===4?"2":"3")
console.log(guards.length,"guard resource name lists matched Rust, 6 invalid input or capacity checks passed")
const tableLeaf='component Card(x: number):\n  view:\n    text x\n'
const tableCases=['1','value','value+1','1+2','flag ? a : b','compute(1)','row.value','-value','none','[]'].map(
  e=>'component App:\n  view:\n    Card(x='+e+')\n'+tableLeaf)
for(const body of ['if ok:\n      Card(x=a+1)\n    else:\n      Card(x=b+2)',
  'for row in rows key=row.id:\n      Card(x=row.value)',
  'Card(x=v*2)\n'.repeat(12).trimEnd().replaceAll('\n','\n    '),
  'Card(x=0)\n    Card(x=v*2)']) tableCases.push('component App:\n  view:\n    '+body+'\n'+tableLeaf)
tableCases.push('component App:\n  view:\n    Box(n=1+2)\ncomponent Box(n: number):\n  view:\n    Card(x=n)\n'+tableLeaf,
  'component App:\n  view:\n    Box():\n      Card(x=1+2)\ncomponent Box:\n  slot\n  view:\n    if gate:\n      children\n'+tableLeaf)
const stateLeaf='component Counter(x: number):\n  state a = b\n  state b = x\n  state c = a + b\n  view:\n    text c\n'
for (const body of ['Counter(x=value)', 'Counter(x=2+3)', 'Counter(x=value)\n    Counter(x=2)',
  'if ok:\n      Counter(x=value)\n    else:\n      Counter(x=alt)',
  'for row in rows key=row.id:\n      Counter(x=row.value)',
  'Counter(x=7)\n'.repeat(12).trimEnd().replaceAll('\n','\n    ')])
  tableCases.push('component App:\n  state value = 2\n  view:\n    '+body+'\n'+stateLeaf)
tableCases.push('component App:\n  view:\n    Box()\ncomponent Box:\n  state start = 1\n  view:\n    Counter(x=start)\n'+stateLeaf,
  'component App:\n  view:\n    Box():\n      Counter(x=n)\ncomponent Box:\n  slot\n  view:\n    if gate:\n      children\n'+stateLeaf)
for (const value of ['1','v','a+1','compute(3)','flag ? a : b']) {
  const panel='component Panel(x: number = '+value+'):\n  view:\n    text x\n'
  tableCases.push('component App:\n  view:\n    Panel()\n'+panel,'component App:\n  view:\n    Panel(x=other)\n'+panel)
}
for (const value of ['flag ? none : x','flag ? [] : xs','[none]','some([])']) {
  tableCases.push('component App:\n  view:\n    Card(x='+value+')\n'+tableLeaf)
}
for(const value of ['name','"text"','fullName(user)','flag ? a : b','a+b']) {
  tableCases.push('component App:\n  provide:\n    title = '+value+'\n  view:\n    Label()\n'+injectedLeaf)
}
tableCases.push('component App:\n  provide:\n    title = get(name)\n  view:\n    Box():\n      Label()\ncomponent Box:\n  slot\n  provide:\n    title = lower(user)\n  view:\n    Label()\n    children\n'+injectedLeaf,
  'component App:\n  view:\n    Box(n=2+3)\ncomponent Box(n: number):\n  provide:\n    title = n\n  view:\n    Label()\n'+injectedLeaf)
tableCases.push('component App:\n  view:\n    match chosen:\n      some(x):\n        Card(x=x+1)\n      none:\n        Card(x=b+2)\n'+tableLeaf)
const deviceLeaf='component Panel:\n  resource viewport = exactViewport() as shape Viewport\n  resource page = exactPage() as shape Page\n  state initial = viewport\n  view:\n    text page\n'
for (const body of ['div','Panel()','Panel()\n    Panel()','if open:\n      Panel()']) {
  tableCases.push('component App:\n  view:\n    '+body+'\n'+deviceLeaf,
    'component App:\n  resource site = fetch() as shape Item\n  state a = 1 persist\n  view:\n    '+body+'\n'+deviceLeaf)
}
tableCases.push('component App:\n  members "part"\n  view:\n    Panel()\n'+deviceLeaf,
  'component App:\n  view:\n    Panel()\n    Other()\n'+deviceLeaf+deviceLeaf.replace('Panel','Other'),
  'component App:\n  view:\n    Panel()\ncomponent Panel:\n  state a = 1 persist\n  view:\n    text a\n',
  'component App:\n  state a = 1 persist\n  view:\n    Panel()\n    Panel()\ncomponent Panel:\n  state n = 1 persist\n  view:\n    text n\n')
tableCases.push('component App:\n  view:\n    Panel()\ncomponent Panel:\n  task timer mount:\n    every(1000, tick)\n  view:\n    div\n',
  'component App:\n  task timer mount:\n    every(1000, tick)\n  view:\n    Panel()\n'+deviceLeaf)
for(const pattern of ['A(x)', 'A(_, x)', 'A', 'Status.Ok(x)']) {
  tableCases.push('component App:\n  view:\n    match tag:\n      '+pattern+':\n        Counter(x=x)\n      B(y):\n        Counter(x=y+1)\n      _:\n        Counter(x=n+2)\n'+stateLeaf)
}
for(const handler of ['store','store()','store(title)','store(title,more)']) {
  const panel='component Editor(title: string):\n  state saved = ""\n  action store:\n    saved = title\n  view:\n    div handler='+handler+'\n'
  tableCases.push('component App:\n  view:\n    Editor(title=name)\n'+panel,
    'component App:\n  view:\n    Editor(title=make(name))\n    Editor(title=other)\n'+panel)
}
for(const callback of ['run','run(item)','run(x,y)']) {
  for(const send of ['go','go()','go(extra)']) {
    tableCases.push('component App:\n  view:\n    Editor(go='+callback+')\ncomponent Editor(go: action):\n  view:\n    div handler='+send+'\n',
      'component App:\n  provide:\n    go = '+callback+'\n  view:\n    Editor()\ncomponent Editor:\n  inject:\n    go: action(string)\n  view:\n    div handler='+send+'\n')
  }
}
tableCases.push('component App:\n  view:\n    Panel(run=save(id))\ncomponent Panel(run: action):\n  view:\n    Editor(go=run(row))\ncomponent Editor(go: action):\n  view:\n    div handler=go(value)\n',
  'component App:\n  view:\n    Editor(title=name, go=save(id))\ncomponent Editor(go: action, title: string):\n  action store:\n    value = title\n  view:\n    div handler=store(title)\n')
let tables=0
let retries=0
for(const [mode,kind] of [[38,"tables"],[39,"typed_tables"],[40,"selective_tables"]]) {
  const values=execFileSync("./oracle",[kind],{input:tableCases.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
  assert.equal(values.length,tableCases.length)
  for(const [i,input] of tableCases.entries()) {
    assert.match(values[i],/^\d+ \d+ \d+$/,input)
    let reply=run(input,mode)
    if(reply==="2 0 4294967295") {
      retries++
      reply=run(input,mode,true)
    }
    assert.equal(reply,values[i],input)
    tables++
  }
}
console.log(tables,"instance and thunk tables matched Rust")
assert.equal(retries,2)
console.log(retries,"small expansion loans retried")
const derived=[]
const deriveHead='component App:\n  view:\n    Card(x=a)\n'
const deriveChild='component Card(x: number):\n'
const deriveTail='  view:\n    text label\n'
for (const body of ['  derive label = x\n', '  derive label = x+1\n',
  '  derive label = a\n  derive a = x\n', '  derive a = 1\n  derive label = x\n',
  '  derive unused = x\n  derive label = 5\n', '  derive unused = x\n',
  '  derive a = x\n  derive label = a + a\n',
  '  state y = x\n  derive label = y\n', '  state y = label\n  derive label = x\n',
  '  derive label = x\n  derive other = x+1\n'])
  derived.push(deriveHead+deriveChild+body+deriveTail)
derived.push(deriveHead+'    Card(x=b)\n'+deriveChild+'  derive label = x\n'+deriveTail,
  'component App:\n  view:\n    if gate:\n      Card(x=v+1)\n    else:\n      Card(x=3)\n'+deriveChild+'  derive label = x\n'+deriveTail)
for(const arg of ['v','1','a+1','a.member','v+a']) {
  derived.push('component App:\n  view:\n    Card(x='+arg+')\n'+deriveChild+'  derive a = x\n  derive label = a + a\n'+deriveTail)
}
let dt=0
for(const [mode,kind] of [[66,"tables"],[67,"typed_tables"],[68,"selective_tables"]]) {
  const values=execFileSync("./oracle",[kind],{input:derived.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
  assert.equal(values.length,derived.length)
  for(const [i,input] of derived.entries()) {
    assert.match(values[i],/^\d+ \d+ \d+$/,input)
    assert.equal(run(input,mode,true),values[i],input)
    dt++
  }
}
assert.match(run(derived[0],76),/^2 /)
console.log(dt,"prepared derive tables matched Rust, 1 short scratch check passed")
const loop=deriveChild+'  derive label = second\n  derive second = label\n'+deriveTail
const badDerives=[deriveHead+loop,deriveHead+'    Missing()\n'+loop, deriveHead+'    Card(x=b)\n'+loop]
const refusalsD=execFileSync("./oracle",["errors"],{input:badDerives.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(refusalsD.length,badDerives.length)
let de=0
for(const [i,input] of badDerives.entries()) {
  assert.match(refusalsD[i],/type-derive-cycle/)
  for(const [j,message] of refusalsD[i].split("|").entries()) {
    assert.equal(run(input,69+j,true),message,input)
    de++
  }
}
console.log(de,"ordered derive refusals matched Rust")
let resolved=0
for(const [mode,kind] of [[41,"actions"],[42,"hygienic"]]) {
  const values=execFileSync("./oracle",[kind],{input:programs.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
  assert.equal(values.length,programs.length)
  for(const [i,input] of programs.entries()) {
    assert.equal(run(input,mode),values[i],input)
    resolved++
  }
}
const cycles=[
  "component App:\n  action loop:\n    loop()\n",
  "component App:\n  action a:\n    b()\n  action b:\n    a()\n",
  "component App:\n  action a:\n    if gate:\n      a()\n    else:\n      other()\n",
  "component App:\n  action a:\n    a()\n  view:\n    Missing()\n    div\n",
]
const failures=execFileSync("./oracle",["errors"],{input:cycles.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(failures.length,cycles.length)
for(const [i,input] of cycles.entries()) {
  assert.match(failures[i],/syntax-call-cycle/)
  for(const [j,message] of failures[i].split("|").entries()) {
    assert.equal(run(input,43+j),message,input)
    resolved++
  }
}
const childCycles=[]
for (const view of ['div','Editor()', 'Editor()\n    Editor()', 'Missing()\n    Editor()']) {
  for (const actions of ['action again:\n    again()', 'action a:\n    b()\n  action b:\n    a()'])
    childCycles.push('component App:\n  view:\n    '+view+'\ncomponent Editor:\n  '+actions+'\n  view:\n    div\n')
}
const childErrors=execFileSync("./oracle",["errors"],{input:childCycles.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(childErrors.length,childCycles.length)
for(const [i,input] of childCycles.entries()) {
  assert.match(childErrors[i],/syntax-call-cycle/)
  for(const [j,message] of childErrors[i].split("|").entries()) {
    assert.equal(run(input,82+j,true),message,input)
    resolved++
  }
}
const badTargets=['"oops"', '1', 'missing', 'false', '1+2', 'missing(arg)'].map(arg=>
  'component App:\n  view:\n    Editor(notify='+arg+')\ncomponent Editor(notify: action):\n  action sendIt:\n    notify()\n  view:\n    div\n')
const targetErrors=execFileSync("./oracle",["errors"],{input:badTargets.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(targetErrors.length,badTargets.length)
for(const [i,input] of badTargets.entries()) {
  assert.match(targetErrors[i],/syntax-call-target/)
  for(const [j,message] of targetErrors[i].split("|").entries()) {
    assert.equal(run(input,82+j,true),message,input)
    resolved++
  }
}
console.log(resolved,"action roots and ordered cycle errors matched Rust")
const graphs=[...programs]
const actionLeaf='component Editor(title: string):\n  state saved = ""\n  action store:\n    saved = title\n  view:\n    div\n'
for (const body of ['Editor(title=name)', 'Editor(title=name)\n    Editor(title=alt)', 'if show:\n      Editor(title=name)\n    else:\n      Editor(title=alt)']) {
  graphs.push('component App:\n  view:\n    '+body+'\n'+actionLeaf)
}
for(const body of [
  'store(saved: string):\n    saved = saved',
  'store(saved: string):\n    saved = title + saved',
  'store:\n    let saved = saved\n    saved = saved',
  'store:\n    let title = title\n    saved = title',
  'store:\n    let title = saved\n    if flag:\n      saved = title',
  'store:\n    if flag:\n      let title = saved\n      saved = title\n    else:\n      saved = title',
  'store:\n    if flag:\n      let saved = saved\n      saved = saved\n    saved = saved',
  'store:\n    if flag:\n      let title = title\n      if ok:\n        saved = title\n    else:\n      saved = title',
  'store:\n    if flag:\n      let saved = title\n    else:\n      let title = saved\n      saved = title\n    saved = title',
]) graphs.push('component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('store:\n    saved = title',body))
graphs.push('component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('store:', 'store(title: string):'),
  'component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('saved = title', 'let value = title\n    saved = value'),
  'component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('saved = title', 'if flag:\n      saved = title\n    else:\n      saved = saved'),
  'component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('  view:', '  action clear:\n    saved = ""\n  view:'),
  'component App:\n  provide:\n    title = name\n  view:\n    Editor()\n'+actionLeaf.replace('Editor(title: string):', 'Editor:\n  inject:\n    title: string'),
  'component App:\n  action store:\n    saved = 1\n  view:\n    Editor(title=name)\n'+actionLeaf,
  'component App:\n  view:\n    Child()\ncomponent Child:\n  action go:\n    count = 1\n  view:\n    div\n')
for(let i=0;i<6;i++) {
  graphs.push("component App:\n  action start(x: number):\n    if gate:\n      middle(x)\n    else:\n      end(x)\n  action middle(y: number):\n    let t"+i+" = y\n    end(t"+i+")\n  action end(z: number):\n    total = z\n")
}
graphs.push("component App:\n  action store(x: number):\n    total = x\n",
  "component App:\n  action start:\n    begin()\n    begin()\n  action begin:\n    end()\n  action end:\n    total = 1\n",
  "component App:\n  action start(v: number):\n    mid(v)\n  action mid(value: number):\n    if gate:\n      done(value)\n  action done(result: number):\n    total = result\n")
const both=execFileSync("./oracle",["roots"],{input:graphs.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(both.length,graphs.length)
for(const [i,input] of graphs.entries()) {
  assert.match(both[i],/^\d+ \d+ \d+$/,input)
  assert.equal(run(input,60),both[i],input)
}
const derivedGraphs=[]
for (const argument of ['name','name + suffix','saved','"demo"']) {
  for (const body of ['label = title','label = title + saved','label = alias\n  derive alias = title',
    'label = saved','label = title\n  derive unused = saved']) {
    derivedGraphs.push('component App:\n  view:\n    Editor(title='+argument+')\n'+
      actionLeaf.replace('  action store:', '  derive '+body+'\n  action store:').replace('saved = title', 'saved = label'))
  }
}
for(const body of ['store(label: string):\n    saved = label','store:\n    let label = label\n    saved = label',
  'store:\n    if gate:\n      saved = label\n    else:\n      saved = title']) {
  derivedGraphs.push('component App:\n  view:\n    Editor(title=name)\n    Editor(title=alt)\n'+
    actionLeaf.replace('store:\n    saved = title',body).replace('  action ', '  derive label = title + saved\n  action '))
}
const captured=execFileSync("./oracle",["roots"],{input:derivedGraphs.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(captured.length,derivedGraphs.length)
for(const [i,input] of derivedGraphs.entries()) {
  assert.match(captured[i],/^\d+ \d+ \d+$/,input)
  if (i===derivedGraphs.length-1) assert.match(run(input,79),/^2 /)
  assert.equal(run(input,79,true),captured[i],input)
}
const localGraphs=[]
for (const body of ['store:\n    save()\n  action save:\n    saved = title',
  'store:\n    save(title)\n  action save(value: string):\n    saved = value',
  'store:\n    if gate:\n      save(title)\n  action save(value: string):\n    saved = value + title',
  'store(title: string):\n    save(title)\n  action save(value: string):\n    saved = value + title',
  'store:\n    let title = saved\n    save(title)\n  action save(value: string):\n    saved = value + title',
  'store:\n    save(title)\n  action save(value: string):\n    end(value)\n  action end(last: string):\n    saved = last + title']) {
  for (const use of ['Editor(title=name)', 'Editor(title=a)\n    Editor(title=b)'])
    localGraphs.push('component App:\n  view:\n    '+use+'\n'+actionLeaf.replace('store:\n    saved = title',body))
}
localGraphs.push('component App:\n  view:\n    Editor()\ncomponent Editor:\n  action start:\n    end()\n  action end:\n    count = 1\n  view:\n    div\n')
for(const body of ['store:\n    copyText(title)',
    'store:\n    save(title)\n  action save(value: string):\n    copyText(value)',
    'store:\n    save(title)\n  action save(title: string):\n    saved = title',
    'store:\n    let x = title\n    save(x)\n    save(saved)\n  action save(title: string):\n    saved = title',
    'store:\n    save(title)\n  action save(value: string):\n    let label = value\n    saved = label + title'])
  localGraphs.push('component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('store:\n    saved = title',body))
const invoked=[]
const rootAction='component App:\n  state result = 0\n  action save(v: number):\n    result = v\n'
const notifyEditor='component Editor(notify: action):\n  action sendIt:\n    notify(1)\n  view:\n    div\n'
invoked.push(rootAction+'  view:\n    Editor(notify=save)\n'+notifyEditor,
  rootAction+'  view:\n    Editor(notify=save)\n    Editor(notify=save)\n'+notifyEditor,
  rootAction+'  provide:\n    notify = save\n  view:\n    Editor()\n'+notifyEditor.replace('Editor(notify: action):','Editor:\n  inject:\n    notify: action'),
  rootAction+'  view:\n    Box(event=save)\ncomponent Box(event: action):\n  view:\n    Editor(notify=event)\n'+notifyEditor,
  'component App:\n  view:\n    Box(n=1)\ncomponent Box(n: number):\n  state result = 0\n  action save(v: number):\n    result = n + v\n  view:\n    Editor(notify=save)\n'+notifyEditor,
  rootAction.replace('save(v:', 'save(key: number, v:')+'  view:\n    Box(onSave=save(3))\ncomponent Box(onSave: action):\n  view:\n    Editor(notify=onSave)\n'+notifyEditor,
  rootAction.replace('save(v:', 'save(key: number, v:')+'  provide:\n    notify = save(3)\n  view:\n    Editor()\n'+notifyEditor.replace('Editor(notify: action):','Editor:\n  inject:\n    notify: action'),
  rootAction+'  view:\n    Editor(notify=save)\n'+notifyEditor.replace('  action sendIt:', '  derive x = 1\n  action sendIt:').replace('notify(1)','notify(x)'))
for(const signature of ['action','action(string)']) {
  for(const body of ['notify(title)', 'if gate:\n      notify(title)', 'let t = title\n    notify(t)',
    'save(title)\n  action save(value: string):\n    notify(value)']) {
    for(const prefix of ['', '(first)', '(id + suffix)']) {
      const params=prefix?'key: string, value: string':'value: string'
      invoked.push('component App:\n  state saved = ""\n  action store('+params+'):\n    saved = value\n  view:\n    Editor(title=name, notify=store'+prefix+')\ncomponent Editor(title: string, notify: '+signature+'):\n  action sendIt:\n    '+body+'\n  view:\n    div\n')
    }
  }
}
const matchGraphs=[]
for (const [pattern,otherwise] of [['some(x)','none'],['some(title)','none'],['some(saved)','none'],['some(name)','none'],['Item(x)','_'],['Item(title)','_'],['Item(saved)','_'],['Item(name)','_'],['Item(x, title)','_'],['Item(_, name)','_']]) {
  for (const [then,after] of [['saved = title', 'saved = title'], ['saved = x + title', 'saved = x'],
      ['let title = x\n        saved = title','saved = title'],['if x:\n          saved = title', 'let x = title\n        saved = x']]) {
    const body='match title:\n      case '+pattern+':\n        '+then+'\n      case '+otherwise+':\n        '+after+'\n    saved = title'
    matchGraphs.push('component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('saved = title',body))
  }
}
for(const [arm,end] of [['some(x)','none'],['Ready(x)','_']]) {
  const branch='match value:\n      case '+arm+':\n        notify(x)\n      case '+end+':\n        notify(0)'
  matchGraphs.push(rootAction+'  view:\n    Editor(notify=save)\n'+notifyEditor.replace('notify(1)',branch))
  matchGraphs.push('component App:\n  view:\n    Editor(title=name)\n'+actionLeaf.replace('saved = title',
    branch+'\n  action notify(x: string):\n    saved = title + x'))
}
localGraphs.push(...invoked,...matchGraphs)
const localRoots=execFileSync("./oracle",["roots"],{input:localGraphs.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(localRoots.length,localGraphs.length)
for(const [i,input] of localGraphs.entries()){
  assert.match(localRoots[i],/^\d+ \d+ \d+$/,input)
  assert.equal(run(input,81,true),localRoots[i],input)
}
const fileActions=[...graphs,...derivedGraphs,...localGraphs]
for (const command of ['send change = update(z)', 'refresh data', 'more feed', 'retry data', 'count = z']) {
  const component='component Spare:\n  action outer(x: number):\n    if gate:\n      inner(x)\n    else:\n      inner(0)\n  action inner(y: number):\n    match maybe:\n      case some(z):\n        apply(z)\n      case none:\n        apply(y)\n  action apply(z: number):\n    '+command+'\n'
  fileActions.push(component, rootAction+component, 'component App:\n  view:\n    div\n'+component+component.replace('Spare','Another'))
}
const filesCalled=execFileSync("./oracle",["file_actions"],{input:fileActions.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(filesCalled.length,fileActions.length)
for(const [i,input] of fileActions.entries()) assert.equal(run(input,94,true),filesCalled[i],input)
assert.match(run(fileActions.at(-1),95,true),/^3 /)
console.log(fileActions.length,"file-local action lists matched Rust, 1 stale plan refused")
const retainedActions=[...graphs,...derivedGraphs,...localGraphs]
const retainedResults=execFileSync("./oracle",["roots"],{input:retainedActions.join("\0")+"\0",encoding:"utf8"}).trimEnd().split("\n")
assert.equal(retainedResults.length,retainedActions.length)
for(const [i,input] of retainedActions.entries()){
  const [count,checked,hygienic]=retainedResults[i].split(" ")
  assert.equal(run(input,91,true),[count,checked,checked].join(" "),input)
  assert.equal(run(input,92,true),[count,hygienic,hygienic].join(" "),input)
}
console.log(retainedActions.length*2,"retained action graphs through checked regions matched Rust")
console.log(graphs.length+derivedGraphs.length+localGraphs.length,"checked and hygienic action graphs matched Rust")
assert.match(run(graphs.at(-1),61),/^2 /)
assert.match(run(graphs.at(-1),62),/^3 /)
assert.match(run(graphs.at(-1),64),/^2 /)
assert.match(run(localGraphs[0],87,true),/^2 /)
assert.match(run(localGraphs[0],88,true),/^3 /)
console.log("6 action capacity and stale view refusals passed")
fs.writeFileSync("source.trace",Buffer.concat(trace))
