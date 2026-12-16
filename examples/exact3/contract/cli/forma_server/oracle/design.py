"""Path, mode and diagnostic decisions from the pinned Forma command."""
import json,shutil,random
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma.rs').read_text()
    app=src[src.index('fn app_contract('):].replace('input: &Path','input: &Path, directory: bool').replace('input.is_dir()', 'directory')
    d=src[src.index('pub(crate) fn design('):src.index('/// Each token')]
    manifest=d[d.index('    let root'):d.index('    contract::design_path')].replace('input.is_dir()', 'directory')
    explicit=d[d.index('if input.')+3:d.index(' {\n',d.index('if input.'))]
    modes=src[src.index('    let mut pins ='):src.index('    let Some(tuple)')]
    modes=modes.replace('return ExitCode::from(2);','return json!(-(2+(pin.as_ptr() as usize-modes.as_ptr() as usize) as i64));')
    diag=src[src.index('            let lines: Vec<&str>'):src.index('            if all.iter().all(profiled)')]
    diag=diag.replace('exact_forma::Diagnostic','Diagnostic')
    fmt=src[src.index('fn fmt('):src.index("/// The design's IR")].replace('std::fs::write(path, formatted)','write(path, formatted)')
    body=app+'''
fn manifest(input:&Path,directory:bool)->PathBuf{'''+manifest+'''root}
fn explicit(input:&Path)->bool{'''+explicit+'''}
fn modes(modes:&str)->Value{'''+modes+'''
    let off=|s:&str|s.as_ptr() as usize-modes.as_ptr() as usize;
    json!(pins.iter().flat_map(|(a,v)|[off(a),off(v)-1,off(v)+v.len()]).collect::<Vec<_>>())
}
struct Diagnostic{line:u32}
fn profile(src:&str,all:Vec<Diagnostic>)->Value{'''+diag+'''json!(all.iter().all(profiled))}
'''+fmt
    (w/'design_body.rs').write_text(body)
    shutil.copyfile(g.oracle/'design.rs',w/'design.rs')
    g.rustc('design','design-ref',deps=('serde_json','exact_forma'))
    paths=['','/','/a','./p.forma','.contract','.forma','x.contract','a.b.forma','/a/./app.forma','x/','/tmp/.forma','a//.','a///b.forma/','app.contract/.','dir.app/there','/../.','../x','x/..','./x','/dir//x.contract']
    paths+=sorted({r['argv'][-1] for r in seen if 'argv' in r and len(r['argv'])>=3})
    rows=[('path',p,d) for p in paths for d in (False,True)]
    rng=random.Random(920)
    modes=['','  , , ', 'a=1','a=a,b=a, a=2','a=b=c', '=a,=', ',a=, b=c','a=1\tb=2','x=y y=1','a','😄=ok',' x= , y=z','a=1,b=1,a=3']
    modes+=[''.join(rng.choices('xyz, =',k=rng.randrange(35))) for _ in range(40)]
    rows.extend(('modes',m) for m in modes)
    for s in ('','color(--a)','\ncolor(--p)\r\n\nx','color(--a)\n','color(--a)\ncolor(--b)'):
        for lines in ([],[1],[2],[1,2],[3],[1,1],[9]):rows.append(('profile',s,lines))
    texts={'','forma app\n','forma t\n\n','bad','forma t\n\ntheme\n  red = #ff0000\n'}
    for r in seen:
        if 'data' in r and r['path'].endswith('.forma') and len(r['data'])<750:
            texts.add(bytes(r['data']).decode())
    rows.extend(('fmt',s,c) for s in sorted(texts) for c in (False,True))
    (w/'design.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_design',['./design-ref']).splitlines()
    out=[(g.oracle/'design.in').read_text()]
    tf=lambda x:str(x).lower()
    for i,((kind,s,*extra),line) in enumerate(zip(rows,lines,strict=True)):
        result=json.loads(line)
        b=literal(s.encode())
        if kind=='path':
            app,manifest,explicit=result
            test=f'cli_forma_explicit(path: {b})=={tf(explicit)}'
            for v,flag in ((app,False),(manifest,True)):
                test+=f' and cli_path_equivalent(s: {b},want: {literal(v.encode())},directory: {tf(extra[0])},manifest: {tf(flag)})'
        elif kind=='modes':
            data=result if isinstance(result,list) else []
            expected=result if isinstance(result,int) else len(data)
            test=f'cli_mode_check(s: {b},want: {literal(bytes(data))},expected: {expected})'
        elif kind=='profile':
            test=f'cli_profile_check(src: {b},want: {literal(bytes(extra[0]))})=={tf(result)}'
        else:
            text,code=result
            test=f'cli_forma_fmt(src: {b},formatted: {literal((text or "").encode())},valid: {tf(text!=None)},check: {tf(extra[0])})=={code}'
        out.append(f'\npub fn test_cli_design_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {test}\n')
    (w/'design_test.lsrk').write_text(''.join(out))
