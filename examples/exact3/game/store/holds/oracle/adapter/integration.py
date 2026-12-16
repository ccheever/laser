"""Install only the three assigned modules in a private Exact3 copy."""
import csv
import os
from pathlib import Path
import re
import runpy
import shutil

from adapter.overlay import body, replace
from adapter.advice import advice
from adapter.holds import holds

HOOK = '''
#[cfg(debug_assertions)]
fn holds_probe() -> &'static str {
    static MODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    MODE.get_or_init(|| std::env::var("HOLDS_PROBE").unwrap_or_default())
}
'''
BUILD = '''
fn main() {
    println!("cargo:rustc-link-search=native={}", env!("STORE_BUILD"));
    for name in ["gs", "holds"] {
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed={}/lib{name}.a", env!("STORE_BUILD"));
    }
}
'''


# Independent of the current overlay and the probe selection. A missing call
# must fail even when the Rust replacement would give the same answer.
EXPECTED = {
    'guard.rs': {'gs_guard_drop', 'gs_guard_new', 'gs_guard_offset', 'gs_guard_read',
                 'gs_guard_watch', 'gs_guard_write', 'gs_guard_set_u64'},
    'holds.rs': {'gs_acquire', 'gs_empty', 'gs_held', 'gs_hold_conflict', 'gs_probe',
                 'gs_release', 'gs_resume', 'gs_shape_matches', 'gs_shape_push', 'gs_writer'},
    'refusal.rs': {'gs_notice'},
}
REQUIRED = frozenset().union(*EXPECTED.values())


def inventory(modules):
    for file,expected in EXPECTED.items():
        calls=set(re.findall(r'\b(gs_\w+)\s*\(',modules[file]))
        if calls != expected:
            raise ValueError(f'{file} missing {sorted(expected-calls)}, unexpected {sorted(calls-expected)}')


def stage_modules(stock, stage):
    stage.mkdir(exist_ok=True)
    (stage/'holds.rs').write_text(holds((stock/'holds.rs').read_text(),replace,body))
    patch=runpy.run_path('holds/oracle/adapter.py')
    patch['install'](stage,stock,replace,body,fixture=False)
    (stage/'refusal.rs').write_text(patch['locate'](advice((stock/'refusal.rs').read_text(),replace),replace))
    return {name:(stage/name).read_text() for name in EXPECTED}


def preflight(rust,work):
    modules=stage_modules(rust/'game/store/src',work/'modules')
    inventory(modules)
    rejected=[]
    for file,tags in EXPECTED.items():
        for tag in sorted(tags):
            if tag=='gs_guard_watch':
                # Audit A1 substitutes the correct watch action in Rust.
                src=modules[file].replace('crate::k::gs_guard_watch(&mask, closing).unwrap()',
                                          '(if mask.bits == 0 {0} else {1 + u32::from(closing)})')
            else:
                src=re.sub(r'\b'+tag+r'\b','rust_replacement',modules[file])
            try:
                inventory({**modules,file:src})
            except ValueError as error:
                assert tag in str(error)
                rejected.append(tag)
            else:
                raise AssertionError('missing call accepted '+tag)
    return sorted(rejected)


def instrument(work, src):
    control=runpy.run_path('holds/oracle/adapter/controls.py')['control']
    inventory({name:(src/name).read_text() for name in EXPECTED})
    entries = set()
    for key, path in [('STORE_BINDINGS', work/'abi/store.rs'), ('HOLD_BINDINGS',work/'loans/holds.rs')]:
        def inject(m):
            tag = m['name']
            if tag not in REQUIRED:
                return m[0]
            assert tag not in entries
            entries.add(tag)
            error = 'LaserError::Fail(9001)' if key=='STORE_BINDINGS' else 'Error::Refused'
            # Each fault runs in a fresh process. Use invalid selectors for
            # address-producing operations so no corrupted pointer can escape.
            wrong={
                'gs_acquire':'6u64 << 32', 'gs_resume':'6u64 << 32',
                'gs_writer':'5u64 << 32', 'gs_probe':'u64::MAX',
                'gs_empty':'(pair as u32) == 0', 'gs_release':'u32::MAX',
                'gs_held':'u32::MAX', 'gs_guard_new':'GsRowLoan::default()',
                'gs_guard_offset':'u64::MAX', 'gs_guard_read':'u32::MAX', 'gs_guard_write':'u32::MAX',
                'gs_guard_set_u64':'u32::MAX', 'gs_guard_drop':'u32::MAX', 'gs_guard_watch':'u32::MAX',
                'gs_shape_matches':'!out_ret', 'gs_shape_push':'GsShape::default()',
                'gs_hold_conflict':'GsConflict { at: u32::MAX, ..Default::default() }',
                'gs_notice':'u32::MAX',
            }[tag]
            def fault(phase):
                replacement='Ok('+wrong+')' if phase=='answer' else 'Err('+error+')'
                condition=' && arg_field == 2' if tag=='gs_held' and phase=='answer' else ''
                return f'''
        #[cfg(debug_assertions)]
        if crate::holds_probe() == "{phase}:{tag}"{condition} && !std::thread::panicking() {{
            static FAULT: std::sync::Once = std::sync::Once::new();
            if !FAULT.is_completed() {{
                FAULT.call_once(|| eprintln!("FAULT {phase}:{tag}"));
                return {replacement};
            }}
        }}
'''
            return m['header'] + fault('skip') + m['ffi'] + fault('discard') + fault('answer') + control(tag) + f'''
        #[cfg(debug_assertions)]
        if crate::holds_probe() == "trace" {{
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| eprintln!("CALLED {tag}"));
        }}
'''
        code = re.sub(r'(?P<header>^ *pub fn (?:r#)?(?P<name>gs_\w+)\([^\n]*\) -> Result<[^\n]*\{)'
                      r'(?P<ffi>.*?^ *(?:let (?:pair|st) = |status\()unsafe \{ [^\n]+;)',
                      inject, path.read_text(), flags=re.S|re.M)
        output = work/path.name
        write(output, code)
        os.environ[key] = str(output)
    assert entries==REQUIRED, entries^REQUIRED
    return sorted(entries)


def write(path, text):
    if not path.exists() or path.read_text()!=text:
        path.write_text(text)


def install(rust,work):
    dest = work/'adapted'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True)
    game=dest/'game'
    stock=rust/'game/store/src'
    src=game/'store/src'
    for crate in ('store','core'):
        for path in (rust/'game'/crate/'tests').rglob('*'):
            if path.is_file():
                assert path.read_bytes()==(dest/path.relative_to(rust)).read_bytes()
    # Apply overlays in staging, so a warm build sees only changed inputs.
    for file,text in stage_modules(stock,work/'modules').items():
        write(src/file,text)
    write(src/'lib.rs',(stock/'lib.rs').read_text()+HOOK+'''
#[allow(unused_imports,dead_code)]
mod k { include!(env!("STORE_BINDINGS")); }
''')
    write(game/'store/build.rs',BUILD)
    os.environ['STORE_BUILD']=str(work)
    os.environ.pop('HOLDS_PROBE',None)
    entries=instrument(work,src)
    print('Adapted',entries,flush=True)
    return game,entries


def parse(log):
    stats={k:dict(passed=0,failed=0,ignored=0) for k in ('store','core')}
    cases={}
    paths={}
    current=None
    for line in log.splitlines():
        if line.strip().startswith(('Running ', 'Doc-tests ')):
            package=re.search(r'exact[-_]game[-_](store|core)',line)
            current=None
            if not package:
                continue
            active=package[1]
            binary=re.search(r'Running tests/(\w+)(?:/main)?\.rs \((.*)\)$',line)
            if active=='store' and binary:
                paths[binary[1]]=Path(binary[2])
                if binary[1] in ('fallback','lent','shapes'):
                    current=cases[binary[1]]={}
        result=re.match(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',line)
        if result:
            for key,n in zip(['passed','failed','ignored'],result.groups()):
                stats[active][key]+=int(n)
            if current is not None:
                assert len(current)==int(result[1])+int(result[3])
                current=None
        case=re.match(r'test (.+) \.\.\. (ok|ignored)',line)
        if current is not None and case:
            current[case[1]]=case[2]
    assert all(s['passed'] and not s['failed'] for s in stats.values())
    assert set(cases)=={'fallback','lent','shapes'}
    return stats,cases,paths


def shapes(path,game,run):
    results={}
    for option in ('--skip','--exact'):
        args=['--skip','wide'] if option=='--skip' else ['--ignored','--exact','wide']
        output=run(path,'--test-threads=1','--nocapture',*args,cwd=game/'store')
        assert 'test result: ok.' in output
        counts={k:int(n) for n,k in re.findall(r' *(\d+)  (ran|refused, not through the fallback|holds: E\d+)',output)}
        assert counts and counts.get('ran')
        results['sample' if option=='--skip' else 'wide']=counts
    return results


def bypass(game,paths,entries,run,stock_game,stock_paths):
    assert set(entries)==REQUIRED, set(entries)^REQUIRED
    probes={}
    for path in ('oracle/adapter/probes.tsv','holds/oracle/probes.tsv'):
        with Path(path).open() as f:
            for row in csv.DictReader(f,delimiter='\t'):
                domain,tag=row['entry'].split('.')
                if domain in ('store','holds') and tag in REQUIRED:
                    assert tag not in probes
                    probes[tag]=[paths[row['binary']], '--test-threads=1', '--nocapture','--exact',row['case']]
    assert set(probes)==REQUIRED, set(probes)^REQUIRED
    seen={}
    for tag,cmd in sorted(probes.items()):
        def probe(mode,reject=False):
            return run('env','HOLDS_PROBE='+mode,*cmd,cwd=game/'store',reject=reject)
        # The unchanged Rust test also succeeds with every correct Rust answer.
        # Require the actual forwarding witness separately for each entry.
        binary=next(k for k,path in paths.items() if path==cmd[0])
        stock=run('env','HOLDS_PROBE=trace',stock_paths[binary],*cmd[1:],cwd=stock_game/'store')
        assert 'test result: ok. 1 passed' in stock and 'CALLED '+tag not in stock
        good=probe('trace')
        assert 'CALLED '+tag in good and 'test result: ok. 1 passed' in good,(tag,good)
        if tag=='gs_guard_set_u64':
            def records(log):
                return re.findall(r'SCALAR .*',log)
            assert len(records(stock))==2 and records(stock)==records(good)
        sentence=''
        if tag=='gs_notice':
            sentence=next(line for line in stock.splitlines() if line.startswith('`Source` of entity'))
        def forwarded(log):
            assert 'test result: ok. 1 passed' in log and log.count('ATTEMPT '+tag)==1,(tag,log)
            if sentence:
                assert sentence in log
            return log.count('FORWARDED '+tag)==1
        assert forwarded(probe('forward:'+tag))
        restored=run('env','HOLDS_PROBE=stock:'+tag,'HOLDS_SENTENCE='+sentence,*cmd,cwd=game/'store')
        assert not forwarded(restored),tag
        for phase in ['skip','discard','answer']:
            fault=phase+':'+tag
            bad=probe(fault,True)
            assert 'FAULT '+fault in bad and 'panicked at' in bad and 'test result: FAILED' in bad,(tag,bad)
        seen[tag]=cmd[-1]
    return seen


def compare(rust,work,target,run):
    for var in ('SHAPES_PROGRAMS','SHAPES_REPLAY','HOLDS_PROBE','HOLDS_SCALAR_OUTPUT'):
        os.environ.pop(var,None)
    packages=['--locked','--offline','-p','exact-game-store','-p','exact-game-core']
    def suite(game,directory,name):
        os.environ['CARGO_TARGET_DIR']=str(directory)
        log=run('cargo','test',*packages,cwd=game)
        (work/(name+'.log')).write_text(log)
        stats,cases,paths=parse(log)
        verdicts=shapes(paths['shapes'],game,run)
        print(name,stats,verdicts,flush=True)
        return stats,cases,paths,verdicts

    stock,expected,stock_paths,reference=suite(rust/'game',target,'baseline')
    game,entries=install(rust,work)
    os.environ['CARGO_PROFILE_DEV_DEBUG']='0'
    stats,cases,paths,verdicts=suite(game,work/'integrated-target','integrated')
    assert stats==stock and cases==expected and reference==verdicts
    assert cases['shapes']['wide']=='ignored'
    cases['shapes']['wide']='ok'
    assert all(value=='ok' for group in cases.values() for value in group.values())
    evidence={group:sorted(names) for group,names in cases.items()}
    run('cargo','check','--release',*packages,cwd=game)
    held=runpy.run_path('holds/oracle/conditional/held.py')
    stock_paths['lib'],paths['lib'],scalar=held['build'](rust,game,work,run)
    probes=bypass(game,paths,entries,run,rust/'game',stock_paths)
    return dict(held_scalar=scalar,stock=stock,adapted=stats,assigned=evidence,release_check='passed',
                shape_verdicts=verdicts,entries=entries,stock_answers_rejected=len(probes),
                stock_missing_calls_rejected=len(probes),wrong_answers_rejected=len(probes),skips_and_discards_rejected=probes)
