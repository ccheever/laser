"""Probe the CLI dispatch boundary using each original argv and seeded permutations."""
import json,shutil,random,itertools
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=g.rust/'contract/cli/src'
    data=(src/'forma.rs').read_text()
    run=data[data.index('pub fn run('):data.index("    // The app's components")]
    run+='''    let op=match verb{"check"=>1,"eval"=>2,"ir"=>3,"fmt"=>4,_=>unreachable!()};
    ExitCode(json!([op,0,input,rest.get(1),rest.len()==1,&args[1..]]))
}
'''
    (w/'options_body.rs').write_text(run)
    data=(src/'forma_serve.rs').read_text()
    serve=data[data.index('pub fn run('):data.index('    let mut server =')]
    serve=serve.replace('ExitCode::from(2)','ExitCode(json!([0,4]))')
    (w/'stdio.rs').write_text(serve+'ExitCode(json!([5,0,dir,null,false,args]))}\n')
    shutil.copyfile(g.oracle/'options.rs',w/'options.rs')
    g.rustc('options','options-ref',deps=('serde_json',))
    rows=[r['argv'][1:] for r in seen if 'argv' in r]
    rows.extend([[],['-h'],['?'],['help','--help'],['serve'],['serve','--help'],['serve','x','y'],
                 ['serve','x','--stdio'],['serve','--stdio','--stdio'],['serve','--stdio','a','b'],
                 ['export'],['gen'],['import','css'],['import','dtcg','css'],['import-plan','-h']])
    verbs=['check','eval','ir','fmt','bad']
    for v in verbs:
        for rest in [[],['app'],['-h'],['--help'],['--check'],['--mode','--check'],['-o',''],['--mode','a=b'],['-o'],['--check','--check']]:
            rows.append([v,'app',*rest])
            rows.append([v,*rest,'app'])
    rng=random.Random(741)
    for i in range(70):
        rows.append([rng.choice(verbs),*rng.choices(['','app','lib','-o','--check','--mode','x=y','-h','-'],k=rng.randrange(1,6))])
    (w/'args.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_argv',['./options-ref']).splitlines()
    out=[(g.oracle/'options.in').read_text()]
    none=4294967295
    for i,(argv,line) in enumerate(zip(rows,lines,strict=True)):
        result=json.loads(line)
        op,usage=result[:2]
        offsets=[sum(len(x.encode())+1 for x in argv[:k]) for k in range(len(argv)+1)]
        path=value=tail=none
        check=False
        if op:
            _,_,s,v,check,remaining=result
            tail=offsets[len(argv)-len(remaining)]
            if s!=None:
                if op==5:
                    idx=2 if argv[1]=='--stdio' else 1
                elif v is not None and argv[1] in ('-o','--mode'):idx=3
                elif check and argv[1]=='--check':idx=2
                else:idx=1
                assert argv[idx]==s
                path=offsets[idx]
            if v!=None:
                k=2 if idx==3 else 3
                assert argv[k]==v
                value=offsets[k]
        data=b''.join(x.encode()+b'\0' for x in argv)
        out.append(f'\npub fn test_cli_forma_args_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_forma_argv_check(s: {literal(data)},op: {op},usage: {usage},path: {path},value: {value},tail: {tail},check: {str(check).lower()})\n')
    (w/'options_test.lsrk').write_text(''.join(out))
