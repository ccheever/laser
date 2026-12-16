const assert = require("node:assert/strict")
const fs = require("node:fs")
const {execFileSync} = require("node:child_process")
const {cases, sections, fnResults, pageResults, invalidNodes, invalidStatements}=require("./source-cases.js")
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
tableCases.push('component App:\n  view:\n    Panel()\ncomponent Panel:\n  resource viewport = exactViewport() as shape Viewport when visible\n  view:\n    text viewport\n')
const requestGraphs=[]
for(const arg of ['query', 'query + 1', 'n', '42']) {
  for(const body of ['Editor(query=value)', 'Editor(query=1)\n    Editor(query=other)']) {
    const child='component Editor(query: number):\n  state n = 2\n  resource feed = fetch('+arg+') as shape Item\n'
    const main='component App:\n  view:\n    '+body+'\n'
    for (const command of ['refresh feed', 'more feed', 'retry feed', 'send saved = save(query)', 'let feed = query\n    refresh feed']) {
      const fixture=main+child+'  mutation saved as shape bool refreshes feed\n  action go:\n    '+command+'\n  view:\n    text feed\n'
      requestGraphs.push(fixture)
      tableCases.push(fixture)
    }
    const view='  view:\n    text feed\n'
    tableCases.push(main+child+view,main+child+'  resource screen = exactPage() as shape Page\n'+view,
      main+child.replace(' as shape Item',' when query as shape Item')+view)
  }
}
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
localGraphs.push(...requestGraphs)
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
