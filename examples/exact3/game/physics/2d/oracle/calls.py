"""Additional native diagnostics. Record successful planar ABI calls by Rust case."""
import hashlib,json,os,re
from contact_tests import install,test_flags
from overlay import copy_source,game,s
from results import counts

def trace(run):
    # Instrument only the scratch bindings. No changes to K or test files.
    src=copy_source('calls')
    install(src,True,True)
    abi=(s/'abi/p2.rs').read_text()
    names=[]
    def mark(m):
        name=m[1]
        names.append(name)
        return m[0]+'''
    std::thread_local! {static HIT: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};}
    HIT.with(|hit| if !hit.replace(true) {
        eprintln!("@p2-hit\\t{}\\t'''+name+'''",std::thread::current().name().unwrap_or(""));
    });'''
    code=re.sub(r'(?m)^pub fn p2_(\w+)\(.*\{\n(?:    .*\n)*?    LaserError::from_status\(st\)\?;',mark,abi)
    assert len(names)==len(set(names))==len(re.findall(r'(?m)^pub fn p2_',abi))>0
    (s/'observe.rs').write_text(code)
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=p2_bridge','observe.rs',
        '-O','-L.','-lstatic=p2','-o','libobserved.rlib')
    _,flags=test_flags()
    flags[-1]="p2_bridge=libobserved.rlib"
    # Use unoptimized Rust with overflow and debug checks.
    flags[4]='-Copt-level=0'
    env=dict(os.environ,CARGO_PKG_NAME='exact-game-physics-2d',CARGO_MANIFEST_DIR=str(src.parent))
    result={'command':'./check.sh trace','source_sha256':hashlib.sha256((s/'p2.lsrk').read_bytes()).hexdigest(),'cases':{}}
    def observe(name,filters):
        log=run(s/name,'--test-threads=2','--show-output',*filters,negative=True)
        (s/(name+'.log')).write_text(log)
        result['cases'][name]=parse(name,log)
    run(*flags,src/'lib.rs','-o','unit',env=env)
    observe('unit',[])
    (s/'unit').rename(s/'extra_unit')
    observe('extra_unit',['--ignored','geometry_corpus::','assembly::','publication_tests::','sequence_tests::'])
    flags[3]='--crate-type=rlib'
    library=s/'libexact_game_physics_2d.rlib'
    run(*flags,src/'lib.rs','-o',library,env=env)
    flags=flags[:2]+['--test']+flags[4:]+['-L','dependency=.','--extern','exact_game_physics_2d='+str(library)]
    for file in sorted((src.parent/'tests').glob('*.rs')):
        if file.stem in ('continuation','stacks','retained_allocation','benchmark','drawn'):continue
        assert file.read_bytes()==(game/'physics/2d/tests'/file.name).read_bytes()
        run(*flags,file,'-o',file.stem,env=env)
        observe(file.stem,['--include-ignored'])
    (s/'calls.json').write_text(json.dumps(result,indent=2)+'\n')
    if any(status=='FAILED' for cases in result['cases'].values() for status,_ in cases.values()):
        raise SystemExit(1)

def parse(name,log):
    c=counts(log)
    cases=dict(re.findall(r'^test (.+?) \.\.\. (ok|FAILED)$',log,re.M))
    assert c['binaries']==1 and len(cases)==sum(c['counts'][:2])>0,c
    hits={key:set() for key in cases}
    # Nested workers use the parent test's captured output even when unnamed.
    blocks=re.split(r'(?m)^---- (.+?) stdout ----$',log)
    for case,output in zip(blocks[1::2],blocks[2::2]):
        if case+' - should panic' in hits:case+=' - should panic'
        assert case in hits,case
        hits[case].update(re.findall(r'@p2-hit\t[^\n\t]*\t(\w+)',output))
    assert hits.keys()==cases.keys()
    print(name,c['counts'],'with calls',sum(map(bool,hits.values())),flush=True)
    return {key:[cases[key],sorted(v)] for key,v in sorted(hits.items())}
