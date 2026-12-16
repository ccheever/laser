"""Run Forma's original dispatch among standalone and app-backed providers."""
import json,shutil,itertools
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma.rs').read_text()
    body=src[src.index('    let app = match apart'):src.index('/// Each SVG the build reads')]
    body=body.replace('contract::forma_params::AppParams::default()', 'App::default()').replace('contract::forma_params::params_of(&built)','params()').replace('std::fs::','')
    body=body.replace('exact_forma::check(&src, &contract_lower::forma_vocab())','fold(5)')
    body=body[:body.index('        (_, false) =>')]+'''        (_, false) => fold(6),
        (false, true) => fold(7).and_then(|_|fold(8)),
'''+body[body.index('    };\n    let folding = match folded'):]
    body=body[:body.index('            for d in &all')]+'''            if stage(9,0)>0{return ExitCode::from(2);}
            return ExitCode::from(1);
        }
    };
    if apart{stage(10,0);}
    stage(11,0);
    let svgs=();
'''+body[body.index('    let refused = match admission('):]
    body=body[:body.index('        for (file, line, col, id, message)')]+'''        stage(13,0);return ExitCode::from(1);
    }
    match (verb,rest) {
        ("check",[])=>{stage(14,0);ExitCode::SUCCESS}
'''+body[body.index('        ("eval", []) => eval'):]
    body=body.replace('println!("{}", ir(&src, &app, &folding));','let _=ir(&src,&app,&folding);')
    (w/'frontend_body.rs').write_text('''fn run(verb:&str,rest:&[String],apart:bool)->ExitCode{
    let input=String::from("src");
    let built=app_contract(Path::new(&input));
'''+body)
    shutil.copyfile(g.oracle/'frontend.rs',w/'frontend.rs')
    g.rustc('frontend','frontend-ref',deps=('serde_json',))
    verbs=['check','eval','ir','fmt']
    rows=[]
    for verb in verbs:
        for flags,present,apart in itertools.product(range(16),[True,False],[True,False]):
            if apart and (not present or flags!=0):continue
            rows.append((verb,flags,present,apart,verb=='ir',0,0))
    for op,n in [(3,-1),(5,-2),(6,-2),(7,-2),(8,-2),(4,1),(4,2),(5,-1),(6,-1),(7,-1),(8,-1),(12,1),(12,-1),(15,2),(17,-1)]:
        for verb in verbs:
            for flags in (0,1,2):
                rows.append((verb,flags,True,False,True,op,n))
                rows.append((verb,flags,True,False,False,op,n))
    rows.append(('ir',0,True,False,False,0,0))
    (w/'frontend.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_frontend',['./frontend-ref']).splitlines()
    out=[(g.oracle/'frontend.in').read_text()]
    known=set()
    for (verb,_,_,apart,output,_,_),line in zip(rows,lines,strict=True):
        trace,code,temp,fallback=json.loads(line)
        encoded=bytes(v for op,r in trace for v in [op,r+2])
        args=f'verb: {verbs.index(verb)+1},apart: {apart},output: {output},trace: {literal(encoded)},code: {code},temp: {temp},fallback: {fallback}'.replace('True','true').replace('False','false')
        if args in known:continue
        known.add(args)
        out.append(f'\npub fn test_cli_frontend_{len(known)}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_frontend_check({args})\n')
    (w/'frontend_test.lsrk').write_text(''.join(out))
