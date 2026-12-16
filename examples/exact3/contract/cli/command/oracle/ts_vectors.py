"""Run the original TS driver code against a temporary recording binary."""
from pathlib import Path
import json,shutil,os,subprocess
from verify_vectors import literal

def prepare(rust,work):
    src=(rust/'contract/cli/src/build.rs').read_text()
    parser=src[src.index("struct Options<"):src.index("/// `--entry`: the named widget")]
    error=src[src.index("fn error("):src.index("fn report(")]
    entry=Path(__file__).with_name('ts.rs').read_text()
    shutil.copyfile(rust/'contract/cli/src/build/ts.rs',work/'upstream_ts.rs')
    (work/'ts_observe.rs').write_text(parser+error+entry)
    args=(work/'dev.args').read_text().splitlines()
    args[2]='ts_observe.rs'
    args[4]='ts-observer'
    (work/'ts.args').write_text('\n'.join(args)+'\n')

def replies(work):
    base=work/'ts-tools'
    (base/'bin').mkdir(parents=True,exist_ok=True)
    shutil.copy(work/'ts-observer',base/'bin/exact-ts-build')
    tests=[Path(__file__).with_name('ts.in').read_text()]
    def case(raw):
        env={'EXACT_TS_TOOLS_DIR':str(base),'TS_REPLY':raw}
        p=subprocess.run(['./ts-observer','demo.contract'],cwd=work,env=env,capture_output=True,check=True)
        status,a,b,rest,*pos=json.loads(p.stdout)
        a,b=a.encode(),b.encode()
        located,line,col=0,0,0
        if status:tail=bytes(rest)
        elif rest=='demo.contract':tail=b''
        else:
            located=1
            tail=rest.encode()
            line,col=pos
        tests.append(f'pub fn test_cli_ts_{len(tests)}() -> bool:\n\treturn cli_ts_compare(s: {literal(raw.encode())},expected: {literal(a+b+tail)},status: {status},a: {len(a)},b: {len(a+b)},located: {located},line: {line},col: {col})\n')
    for raw in [
        '{"Ok":-52}',
        '{"Ok":[-9223372036854775808]}',
        '{"Ok":"'+ 'a'*150 +'"}',
        '{"Err":{"first":1,"second":2},"Ok":[]}',
        '{"Err":{"ignored":[1,2],"location":{"file":"a.ts","line":4,"col":0}}}',
        '{"Err":{"ignored":{"test":true},"location":{"file":"a.ts","line":4,"col":0}}}',
        '[]',
        '{}',
        'null',
        'false',
        '"Ok"',
        '1',
        '{"Bad":[]}',
        '{"Ok":{}}',
        '{"Ok":null}',
        '{"Ok":[1]}',
        '{"Ok":[false]}',
        '{"Ok":[{}]}',
        '{"Ok":["x",[]]}',
        '{"Ok":[],"Err":null}',
        '"Oops"',
        '"Err"',
        '{"Ok":"test"}',
        '{"Ok":42}',
        '{"Ok":-4.25}',
        '{"Ok":[null]}',
        '{"Err":true, "x":1}',
        '{"Ok":["x","y"],"Err":null}',
        '\n  false',
        '{"Ok": [  false]}',
        '{"Ok": [  [] ]}',
        '{ "Ok": [ ]  ,"Ok": [] }',
        '{"Ok":1.0}',
        '{"Ok":1e2}',
        '{"Ok":1.234567890123}',
        '{"Ok":-0}',
        '{"Ok":"a\\nb"}',
        '{"Ok":[]}foo',
        '{"Err":0,"Ok":0}',
        '  {}',
        '',
        '{',
        'x',
        '{"Ok": [',
        '{"Ok": ["a","b"]} true',
        '{"Err": {"code":"A","code":"B"}}',
        '{"Ok":"\\u0000"}',
        '{"Ok":"\\u0001"}',
        '{"Ok":"\\u0027"}',
        '{"Ok":"A\\"B"}',
        '{"Ok":"\\t"}',
    ]:
        case(raw)
    for parts in [[],['one'],['',''],['a','b','c','d'],['日\x00"','\\s\n🎯']]:
        case(json.dumps({'Ok':parts}))
    for payload in ['', 'z','xx','1g','0042','4942433002','004243300200','494243300200','49424330020000abEF']:
        case(json.dumps({'Ok':['code','manifest',payload]}))
    for v in [0,1,3,9,10,99,100,255,256,1024,32768,65535]:
        case(json.dumps({'Ok':['code','meta',(b'IBC0'+v.to_bytes(2,'little')).hex()]}))
    for refusal in [None,True,23,[],{},'test',{'code':7,'message':[]},{'code':'','message':''},{'message':'refuse'}]:
        case(json.dumps({'Err':refusal}))
    for key in ['line','col','file']:
        for value in [False,-1,0,1,2.0,12,4294967295,4294967296,None,'0','']:
            loc=dict(file='README 日.md',line=42,col=3)
            loc[key]=value
            case(json.dumps({'Err':dict(code='ts',message='type mismatch',location=loc)}))
    (work/'ts_test.lsrk').write_text('\n'.join(tests))
    print(len(tests)-1,'driver result comparisons')

def provider(cli,work):
    # Copy the dependency's exact declarations without the other plan tables.
    src=(cli/'vendor/plan/semantics/sources.lsrk').read_text()
    shared=(cli/'vendor/plan/shared/plan.lsrk').read_text()
    lines=[next(x for x in shared.splitlines() if x.startswith('const PLAN_NONE:')),
           next(x for x in src.splitlines() if x.startswith('const PLAN_RUNNER_OWNED_SOURCES:')),
           src[src.index('fn plan_semantics_words'):src.index('@export_abi\npub fn plan_account_field')]]
    (work/'plan_sources.lsrk').write_text('\n'.join(lines))

def requests(rust,work):
    cases=[Path(__file__).with_name('requests.in').read_text()]
    vnext=(rust/'contract/cli/tests/vnext/llp1223_002.rs').read_text()
    fetch=vnext.split('let normalized_port_ok = r#"')[1].split('"#;')[0]
    ext='type Item = { id: string }\ncomponent App\n  resource items = load() as shape Item[]\n  resource settings = data() as shape Item[]\n  view\n    text "ok"\n'
    def bit(v):return str(v).lower()
    def lit(s):return literal(s.encode())
    both=fetch.replace('  resource items = load()', '  resource items = load()\n  resource custom = data() as shape Item[]')
    for source in [None,ext,fetch,both]:
        for arg in ['demo.contract','/root.contract','a/b/.//x.contract','日/"space here".contract']:
            for flags in [[],['--dev'],['--dev','--skip-typecheck','--dep-root','a "file"']]:
                env=dict(EXACT_TS_TOOLS_DIR=str(work/'ts-tools'),TS_REPLY='{"Ok":["bundle","meta"]}')
                if source:env['TS_SOURCE']=source
                p=subprocess.run(['./ts-observer',arg]+flags,cwd=work,env=env,capture_output=True,check=True)
                assert json.loads(p.stdout)==[1,'bundle','meta',[]]
                names,modules,fetches=json.loads((work/'sources.json').read_text())
                expected=(work/'request.json').read_bytes()
                text=b''
                slots=[]
                for name in names:
                    slots.extend([len(text),len(name.encode())])
                    text+=name.encode()
                decl=''
                for key,vals in [('names',slots),('ids',modules+fetches)]:
                    decl+=f'\tvar {key}: FixedArray[u32,{max(1,len(vals))}]=fixed_new()\n'
                    for i,val in enumerate(vals):decl+=f'\t{key}[{i}]={val}\n'
                dep=flags[-1] if '--dep-root' in flags else ''
                types='declare const 日: "test";\n'
                cases.append(f'pub fn test_cli_request_{len(cases)}() -> bool:\n'+decl+
                    f'\treturn cli_ts_compare_request(path: {lit(arg)},types: {lit(types)},dep: {lit(dep)},have: {bit(bool(dep))},dev: {bit("--dev" in flags)},skip: {bit("--skip-typecheck" in flags)},text: {literal(text)},names: names.as_slice().take({len(slots)}),supplied: ids.as_slice().take({len(modules+fetches)}),expected: {literal(expected)})\n')
    (work/'requests_test.lsrk').write_text('\n'.join(cases))
    print(len(cases)-1,'driver requests')

def io_cases(work):
    from itertools import product
    tests=[Path(__file__).with_name('ts_io.in').read_text()]
    def bit(v):return str(bool(v)).lower()
    def probe(args,env):
        return json.loads(subprocess.run(['./ts-observer']+args,cwd=work,env=env,capture_output=True,check=True).stdout)
    for path in ['hello.plan','/hello.plan','x/./y//z','w/space 日/app.plan']:
        for code,decl,count in product(range(2),range(2),range(3)):
            primary,data,rows=probe(['record-publication',path,str(code),str(decl),str(count)],{})
            assert primary==path and bytes(data)==b'PLAN'
            steps=[]
            for j,(name,values) in enumerate(rows+[['',[]]]):
                kind={b'B':1,b'M':2,b'\7\10\11':3,b'A':4,b'Y':4,b'D':5,b'':0}[bytes(values)]
                item=int(bytes(values)==b'Y')
                steps.append(f'\tif not cli_ts_compare_path(path: {literal(path.encode())},count: {count},index: {j},kind: {kind},item: {item},bytecode: {bit(code)},decl: {bit(decl)},expected: {literal(name.encode())}): return false')
            tests.append(f'pub fn test_cli_sidecar_{len(tests)}() -> bool:\n'+'\n'.join(steps)+'\n\treturn true\n')
    (work/'io_test.lsrk').write_text('\n'.join(tests))
    print(len(tests)+1,'I/O comparisons')

def ibc(work):
    from random import Random
    rng=Random(1703)
    tests=[Path(__file__).with_name('ibc.in').read_text()]
    payloads=['','a','fg','G1','0','00','494243300200','494243300200ff','494243300000','49424330FFFF']
    for n in range(32):
        payloads.extend([(b'IBC0\2\0'+rng.randbytes(n)).hex().upper(),
                         (b'IBC0'+rng.randbytes(n)).hex(),rng.randbytes(n).hex()])
    for raw in payloads:
        result=json.loads(subprocess.run(['./ts-observer','record-ibc',raw],cwd=work,capture_output=True,check=True).stdout)
        valid='Ok' in result
        data=bytes(result['Ok']) if valid else result['Err'].encode()
        tests.append(f'pub fn test_cli_ibc_{len(tests)}() -> bool:\n\treturn cli_compare_ibc(raw: {literal(raw.encode())},expected: {literal(data)},valid: {str(valid).lower()})\n')
    from itertools import product
    def bit(v):return str(bool(v)).lower()
    keys=['EXACT_TS_TOOLS_DIR','XDG_CACHE_HOME','HOME','USERPROFILE']
    for path in ['root','xdg/exact/ts-tools','home/.cache/exact/ts-tools','profile/.cache/exact/ts-tools','exact/ts-tools','.cache/exact/ts-tools']:
        f=work/path/'bin/exact-ts-build'
        f.parent.mkdir(parents=True,exist_ok=True)
        f.touch()
    for vals in product([None,'','root'],[None,'xdg',''],[None,'home',''],[None,'profile']):
        env={k:v for k,v in zip(keys,vals) if v is not None}
        result=json.loads(subprocess.run(['./ts-observer','record-driver'],cwd=work,env=env,capture_output=True,check=True).stdout)
        expected=Path(result).relative_to(work.resolve()).as_posix().encode() if result else b''
        call=','.join(f'{key}: {literal((v or "").encode())}' for key,v in zip(['root','cache','home','profile'],vals))
        tests.append(f'pub fn test_cli_driver_{len(tests)}() -> bool:\n\treturn cli_ts_compare_driver({call},c: {bit(vals[1]!=None)},h: {bit(vals[2]!=None)},p: {bit(vals[3]!=None)},expected: {literal(expected)})\n')
    (work/'ts_test.lsrk').write_text('\n'.join(tests))
def debug_provider(cli,work):
    api=cli/'vendor/layout/api'
    types=(api/'shared.lsrk').read_text()
    records=[]
    for name in ['LaSpan','LaShapeParagraph']:
        start=types.index('record '+name+':')
        records.append(types[start:types.index('\n\n',start)])
    body=(api/'text/debug.lsrk').read_text()
    wrapper="""pub fn cli_debug_str(s: Slice[u8], edit dst: Slice[u8]) -> u32:
	facets no_gc, fuel
	let row=LaShapeParagraph(id: 0,text: LaSpan(start: 0,count: s.len),hash: 0)
	return la_shape_paragraph_debug_fmt(p: row,store: s,edit dst:)
"""
    (work/'debug_str.lsrk').write_text('\n'.join(['from "text.lsrk" import base_scalar',*records,body,wrapper]))
