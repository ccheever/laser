from pathlib import Path
import ast, os, random, re
crate=Path(os.environ["RUST_TREE"])/"contract/syntax"
inputs=set()
for file in sorted((crate/"tests").rglob("*.rs"))+[crate/"src/parser/collections_tests.rs"]:
    for literal in re.finditer(r'r#"(.*?)"#|"(?:[^"\\]|\\.)*"',file.read_text(),re.S):
        try:
            s=literal[1] if literal[1] is not None else ast.literal_eval(literal[0])
        except (ValueError,SyntaxError):continue
        if not re.match(r'\s*(component|members|source|collection|routes|always|after|never) ',s) or '{' in s or '\x00' in s:continue
        inputs.add(s)
def component(body):
    return 'component A:\n'+''.join('  '+line+'\n' for line in body.splitlines())
for body in [
    'state n: number = 1 persist','state n = 1\nderive d = n',
    'params:', 'params:\n  if: box-shadow = "a" range="1" step=2',
    'params:\n  x: color = 3','params:\n  x: color = "" unknown=1',
    'params:\n  x: color = "" help="a" help="b"','params:\n  x: color = "" step=y',
    'params:\n  x: color = ""\n  x: size = ""',
    'mutation x','mutation x parallel then save','mutation x queue parallel',
    'mutation x as remote X3RS','mutation x as remote X3WD',
    'mutation x as shape option<Id<Entity, number>[]>','mutation x as shape action(s: string, number?,)',
    'mutation x as shape enum<"e", "é">','mutation x as shape enum<"a","a">',
    'mutation x as shape enum<name>', 'mutation x as shape Id<A, float>',
    'mutation x as shape list<A>', 'mutation x as shape string??',
    'mutation x as shape number[4294967295]', 'mutation x as shape number[4294967296]',
    'mutation x as shape number[0]', 'mutation x as shape number[1.0]',
    'resource r = fetch(1) with x, y when a as shape string else empty() transient keep',
    'resource r = fetch() for i in xs key=i.id','resource r = fetch() for i in xs with a',
    'resource r = fetch() for i in xs else empty()', 'resource r = fetch() for i in xs when b',
    'resource r = fetch() else []','resource r = fetch() when b keep','resource r = fetch() keep when b',
    'resource r = fetch() pages c: string', 'resource r = fetch() pages c: string next p => none',
    'resource r = fetch() pages c: string next (p,p) => none limit 2',
    'sequence s','sequence s mount','sequence s mount:\n  play(tracks, bpm=60, ended=done)',
    'sequence s key=k:\n  play()','sequence s when active key=k:\n  foo(x)',
    'sequence s mount:\n  play(t, 2)','sequence s mount:\n  play(t, ended=1)',
    'sequence s mount:\n  play(t, ended=x, ended=y)',
    'tool save writes additive closed idempotent "Save" = update returns n fails when err available when can',
    'tool t reads "ok" = a\n  returns x\n  fails when b','tool t writes "s" = a returns x returns y',
    'tool t writes closed closed "x" = x','tool t reads additive "hi" = a','tool t destroys x','tool t unknown',
    'task t mount:\n  every(frame, fire)', 'task t key=k:\n  change(act)', 'task t when x:\n  after(20, done)',
    'task t mount:\n  after(frame, act)','task x mount','task x','task t mount:\n  unknown()',
    'task t mount:\n  every(1, act)\n  after(2, act)',
    'always "p":\n  expect state x in true false some none [] "s" -1',
    'after "save" "frame":\n  expect state x == old + 1\n  only writes x y\n  command run 1 true',
    'after clock "tick":\n  expect state x == not old\n  writes none','never refuses "save"',
    'always "p":\n  expect old(x)','always "p":\n  expect state x stays 42',
    'action set:\n  requires ok\n  x = 1','requires ok','action a:\n  write ok = xs.put(x)',
    'action a:\n  write xs.del(x)','action a:\n  write xs.set(x) then done',
    'action a:\n  write xs.remove(x)\n    else f',
    'members "other.contract"','slot footer','provide:\n  x\n  y = 2',
    'slot\nslot','/- state ignore = true\nstate live = 1','params:\n  x: color = "s"\nview:\n  text "ok"',
]:
    inputs.add(component(body))
for test in ['== 2','== old','== old - -2','in none some','>= -1','<= 4','whole','stays "a"','in bad','other']:
    for head in ['after clock','always']:
        inputs.add(f'{head} "p":\n  expect state x {test}\n')
for arg in ['2','0','-1','1.0','n','1 + 1','4294967296','2 for x in xs','2 keep','2 else empty()']:
    inputs.add(component('resource r = fetch() pages c: string next (p,prev) => p.next limit '+arg))
for src in [
    'source get(id: Id<User>, q: string) -> Page:\n  url "foo"\n  max-pages - 2',
    'source get() as remote X3RS:\n  /- header "t"\n  url "x"',
    'source load() as remote X3WD:', 'source f() as remote 1', 'source f() as shape T:',
    'source f() -> T:\n  url +','source f(name: T, name:T) -> T:',
    'collection xs: X key (a,b) from get()\n  order (a,b)\n  name from "/name"',
    'collection xs: X key id origin\n  partition account keep-sealed\n  order (name desc)',
    'collection xs: X:\n  key id', 'collection xs: X key id origin\n  order (name down)',
    'collection xs: X key id origin\ncollection xs: X key id origin',
    'collection xs: X key (id,id) origin','collection xs: X key (id) origin',
    'collection xs: X key (id,kind) origin','collection xs: X key id from get()',
    'collection xs: X key id from get()\n  order served',
    'routes main:\n  home "/" Home\n  tab item "/users/:id: uint" ?show: bool = true identity modalOnCompact Page',
    'routes main:\n  home "/"\n    ?sort: Order = asc\n    when ok else redirect login\n    child "detail"\n  redirect "/old" -> home status=301',
    'routes main:\n  notfound Error', 'routes main:\n  a "/:x: "',
    'routes main:\n  a "/" split split','routes main:\n  a "/" modal fullscreen',
    'routes main:\n  a "/"\n    b "/"\n    ?late','routes main:\n  redirect "a" -> b status="x"',
]:
    inputs.add(src+'\n')
for route in [
    'home "/:id: int/: lang : Locale/" ?x=-1.25 & y=40 & z=-0 & w=9.0',
    'a "/: a : bool" modalOnCompact fullscreen','a "/" split modal Foo',
    'a "/" render=build Screen','a "/" X Y','a "/" flag=1\n    flag=2',
    'a "/"\n    when ok else redirect b\n    when ok else redirect c',
    'a "/"\n    when ok','a "/"\n    when ok else fail',
    'a "/"\n    b "/"\n    when y','a "/"\n    redirect "a" -> b\n    foo=1',
    'a "/" ?x=-false','a "/" ?x=[]','a "/" ?x: int identity = 123',
    'a','redirect 32','redirect "from"','redirect "from" -> dest bad=2',
    'redirect "/:id:uint" -> dest status=307','/- a "/"\n  b "/"',
    'a "/:x: uint"\n    b "x"\n      c "y"\n    d "z"\n  e "/"',
]:
    inputs.add('routes main:\n  '+route+'\n')
rng=random.Random(5821)
for _ in range(25):
    n=rng.randrange(0,4294967300)
    inputs.add(component('mutation x as shape number['+str(n)+']'))
Path("inputs.bin").write_bytes(b"\0".join(s.encode() for s in sorted(inputs)))
print(len(inputs),"raw parser sources")
