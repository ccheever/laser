from pathlib import Path as P
import os, shutil

def harvest(work,run,mode):
    src=P(os.environ['RUST_TREE'])/'web/src'
    resource=(src/'resource.rs').read_text()
    routes=(src/'routes.rs').read_text()
    def section(left,right,s=resource):
        a=s.index(left)
        return s[a:s.index(right,a)]
    select=section('pub(crate) fn select_template(', '\n}',routes)+'\n}\n'
    enc=section('let encoded = value.bytes()', '                url = url.replace')
    text=select+'fn encode(value:&str)->String {\n'+enc+'encoded\n}\n'
    # Keep framing code and JS literals verbatim. Each dependency returns
    # a different marker so omission or reordering changes the output.
    text+='''fn script(flags:u8)->String {
    let extended=flags&1!=0;
    let has_record=flags&2!=0;
    let turned=flags&4!=0;
    let actions=flags&8!=0;
    let mut js="<script>(()=>{".to_owned();
'''
    text+=section('    js.push_str("const r=document','    let extended = sources')
    text+='    let maximum_start=js.len(); js.push_str("INIT");\n'
    text+=section('    if extended {\n        js.push_str(&sources::helpers','    for (id, r) in plan.resources').replace('&sources::helpers(plan)','"HELP"').replace('sources::has_record(plan)','has_record')
    text+='    js.push_str("ROWS"); let view_body="VIEW"; let view_fns="FNS";\n'
    text+=section('    js.push_str(if turned {','    let view_body = children')
    text+=section('    js.push_str(&view_body);','    let template =\n')
    text+='    if turned {js.push_str("TURN");} js.push_str("ACT"); js.push_str("RUNTIME");\n'
    text+=section('    if page.cold.actions() {','    census.handler_count(').replace('page.cold.actions()','actions')
    text+='    js.insert_str(maximum_start,"MAX"); js\n}\n'
    (work/'select.rs').write_text(text)
    shutil.copy('oracle/script.rs',work)
    run('rustc','--edition=2021',work/'script.rs','-o',work/'script')
    rows=run(work/'script')
    path=P('oracle/script.tsv')
    if mode=='harvest': path.write_text(rows)
    assert rows==path.read_text()

def cases(lit):
    for i,line in enumerate(P('oracle/script.tsv').read_text().splitlines()):
        name,*args,data=line.split('\t')
        want=bytes.fromhex(data)
        if name=='runtime': params=''
        elif name=='template': params=f'turned: 0, can_reask: {args[0]}, '
        elif name=='substitute':
            s,v=[lit(bytes.fromhex(x)) for x in args]
            params=f'url: {s}, name: b"kind", value: {v}, '
        elif name=='script':
            name='emit'
            a,b,c,d=[(int(args[0])>>n)&1 for n in range(4)]
            params=f'extended: {a}, has_record: {b}, turned: {c}, actions: {d}, maximum: b"MAX", initializers: b"INIT", helpers: b"HELP", resources: b"ROWS", view: b"VIEW", functions: b"FNS", turn_setup: b"TURN", activation: b"ACT", runtime: b"RUNTIME", '
        else: raise ValueError(name)
        n=len(want)
        call=f'web_resource_{name}({params}edit dst: buf.as_mut_slice().take_mut'
        yield f'''pub fn test_web_resources_{name}_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8,{max(1,n)}]=fixed_new()
\tif {call}({n}))!={n}: return false
\tif not buf.as_slice().eq_at(0,{lit(want)}): return false
''' + (f'\treturn {call}({n-1}))==-1\n' if n else '\treturn true\n')
