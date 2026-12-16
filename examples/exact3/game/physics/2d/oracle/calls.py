"""Additional native diagnostics. Record successful planar ABI calls by Rust case."""
import hashlib,json,os,re
from contact_tests import install
from pathlib import Path
from overlay import trace_workspace,game,s
from results import counts

def trace(run):
    # Instrument only scratch output. No changes to K or test files.
    ws=trace_workspace()
    src=ws/'game/physics/2d/src'
    install(src,True,True)
    abi=(s/'abi/p2.rs').read_text()
    names=[]
    def mark(m):
        name=m[1]
        names.append(name)
        return m[0]+'''
    std::thread_local! {static HIT: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};}
    HIT.with(|hit| if !hit.replace(true) {
        eprintln!("@p2-abi\\t{}\\t'''+name+'''",std::thread::current().name().unwrap_or(""));
    });'''
    code=re.sub(r'(?m)^pub fn p2_(\w+)\(.*\{\n(?:    .*\n)*?    LaserError::from_status\(st\)\?;',mark,abi)
    assert len(names)==len(set(names))==len(re.findall(r'(?m)^pub fn p2_',abi))>0
    # A Rust binding sees the outer call only. Observe LASER_OK in the
    # generated functions as well, including calls from another K function.
    instrumented=[]
    def observe_return(m):
        assert 'return LASER_OK;' in m[0],m[1]
        instrumented.append(m[1])
        hook='p2_trace_success(%d);'%names.index(m[1])
        return m[0].replace('return LASER_OK;', '{ '+hook+' return LASER_OK; }')
    c=re.sub(r'(?ms)^uint32_t laser_p2_(\w+)\([^\n]*\) \{.*?^}',observe_return,(s/'abi/p2.c').read_text())
    assert sorted(instrumented)==sorted(names) and len(names)<=128
    (s/'observed.c').write_text('extern void p2_trace_success(unsigned int);\n'+c)
    run('clang','-O3','-ffp-contract=off','-Iabi','-c','observed.c','-o','p2.o')
    run('ar','rcs','libp2.a','p2.o')
    code+=r'''
#[no_mangle]
pub extern "C" fn p2_trace_success(index:u32) {
    static NAMES:&[&str]=&'''+json.dumps(names)+r''';
    std::thread_local! {static SEEN: std::cell::Cell<u128> = const {std::cell::Cell::new(0)};}
    SEEN.with(|seen| {
        let bit=1u128 << index;
        if seen.get() & bit == 0 {
            seen.set(seen.get()|bit);
            eprintln!("@p2-hit\t{}\t{}",std::thread::current().name().unwrap_or(""),NAMES[index as usize]);
        }
    });
}
'''
    (s/'observe.rs').write_text(code)
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=p2_bridge','observe.rs',
        '-O','-L.','-lstatic=p2','-o','libp2_bridge.rlib')
    # Let Cargo link the complete test graph, including proc macros on
    # macOS. No pre-existing stock artifacts or guessed directories.
    tests=[]
    for file in sorted((src.parent/'tests').rglob('*')):
        if file.is_file():
            assert file.read_bytes()==(game/'physics/2d'/file.relative_to(src.parent)).read_bytes()
        if file.parent==src.parent/'tests' and file.suffix=='.rs' and file.stem not in (
                'continuation','stacks','retained_allocation','benchmark','drawn'):
            tests.append(file.stem)
    env=dict(os.environ,CARGO_TARGET_DIR=str(s/'trace-target'),CARGO_PROFILE_TEST_OPT_LEVEL='0')
    env['RUSTFLAGS']=env['RUSTDOCFLAGS']=f'-Ldependency={s} --extern p2_bridge={s}/libp2_bridge.rlib'
    args=[arg for name in tests for arg in ('--test',name)]
    build=run('cargo','test','--offline','--locked','--no-run','-p','exact-game-physics-2d',
              '--message-format=json-render-diagnostics','--lib',*args,cwd=ws/'game',env=env)
    binaries={}
    for line in build.splitlines():
        item=json.loads(line)
        if item['reason']=='compiler-artifact' and item.get('executable') and item['profile']['test']:
            name=item['target']['name']
            assert name not in binaries
            binaries[name]=Path(item['executable'])
    unit=binaries.pop('exact_game_physics_2d')
    assert set(binaries)==set(tests)
    binaries.update(unit=unit,extra_unit=unit)
    result={'command':'./check.sh trace','source_sha256':hashlib.sha256((s/'p2.lsrk').read_bytes()).hexdigest(),'cases':{},'bindings':{}}
    def observe(name,filters):
        log=run(binaries[name],'--test-threads=2','--show-output',*filters,negative=True)
        (s/(name+'.log')).write_text(log)
        result['cases'][name],result['bindings'][name]=parse(name,log)
    observe('unit',[])
    check_cases(result['bindings'],only='unit')
    observe('extra_unit',['--ignored','geometry_corpus::','assembly::','publication_tests::','sequence_tests::','work_laws::','restore_contract::'])
    for name in tests:
        observe(name,['--include-ignored'])
    reached={op for suite in result['cases'].values() for _,ops in suite.values() for op in ops}
    assert reached==set(names),sorted(set(names)-reached)
    check_direct(result['bindings'],result['cases'])
    (s/'calls.json').write_text(json.dumps(result,indent=2)+'\n')
    if any(status=='FAILED' for cases in result['cases'].values() for status,_ in cases.values()):
        raise SystemExit(1)

def parse(name,log):
    c=counts(log)
    cases=dict(re.findall(r'^test (.+?) \.\.\. (ok|FAILED)$',log,re.M))
    assert c['binaries']==1 and len(cases)==sum(c['counts'][:2])>0,c
    hits={key:set() for key in cases}
    direct={key:set() for key in cases}
    # Nested workers use the parent test's captured output even when unnamed.
    blocks=re.split(r'(?m)^---- (.+?) stdout ----$',log)
    for case,output in zip(blocks[1::2],blocks[2::2]):
        if case+' - should panic' in hits:case+=' - should panic'
        assert case in hits,case
        direct[case].update(re.findall(r'@p2-abi\t[^\n\t]*\t(\w+)',output))
        hits[case].update(re.findall(r'@p2-hit\t[^\n\t]*\t(\w+)',output))
    for case in cases:
        assert direct[case]<=hits[case],(name,case,direct[case]-hits[case])
    print(name,c['counts'],'with calls',sum(map(bool,hits.values())),flush=True)
    return ({key:[cases[key],sorted(v)] for key,v in sorted(hits.items())},
            {key:sorted(v) for key,v in sorted(direct.items())})

def check_direct(bindings,cases):
    # A call nested in another K function is not evidence that the
    # corresponding Rust method went through its ABI entry.
    expected=json.loads(Path('oracle/direct.json').read_text())
    direct={op for cases in bindings.values() for ops in cases.values() for op in ops}
    missing=set(expected['operations'])-direct
    assert not missing,('missing direct K calls',sorted(missing))
    check_cases(bindings)
    for suite,case,operations in expected['nested']:
        missing=set(operations)-set(cases[suite][case][1])
        assert not missing,('missing nested calls',suite,case,sorted(missing))

def check_cases(bindings,only=None):
    expected=json.loads(Path('oracle/direct.json').read_text())
    for suite,case,operations in expected['cases']:
        if only and suite!=only:continue
        absent=set(operations)-set(bindings[suite][case])
        assert not absent,('missing direct K calls',suite,case,sorted(absent))
