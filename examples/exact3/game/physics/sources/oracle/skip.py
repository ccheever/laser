"""Inject a returned default at individual K call sites, after the real run."""
import os, re, subprocess, json
from pathlib import Path

def instrument(path):
    source=path.read_text()
    pattern=r'(?m)^pub fn (ps_\w+)\(.*\) -> Result<\w+, LaserError> \{'
    def inject(m):
        return m[0]+f'''
        static SKIP:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        if *SKIP.get_or_init(||std::env::var("PS_SKIP").as_deref()==Ok("{m[1]}")){{
            return Ok({'true' if m[1]=='ps_ground' else 'Default::default()'})
        }}'''
    path.write_text(re.sub(pattern,inject,source))
    os.environ.pop('PS_SKIP',None)

def challenges(game,log,evidence):
    # Execute Cargo's actual test binaries. Check that the same cases pass
    # without the fault. Neither a compile error nor a crash counts.
    paths=re.findall(r'^\s+Running .*?source_ground.rs \((.*)\)$',log.read_text(),re.M)
    assert paths, 'missing source_ground test executables'
    probe=ground_probe(game,log)
    evidence['skip']={}
    def execute(path,entry,target=None):
        args=[path,'--test-threads=1']
        if target: args.extend(['--exact',target])
        return subprocess.run(args,cwd=game,env=dict(os.environ,PS_SKIP=entry),
                 stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    for path in [*paths,probe]:
        p=execute(path,'')
        assert p.returncode==0 and 'test result: ok.' in p.stdout
    # Inventory the generated Rust callers. New calls automatically enter
    # the consumer run unless a focused probe already checks the entry.
    src=game/'physics/sources/src'
    inventory={p.stem:sorted(set(re.findall(r'\b(ps_\w+)\s*\(',p.read_text())))
               for p in sorted(src.glob('*.rs')) if p.stem!='k' and p.stem!='slots_tests'}
    evidence['adapter_entries']=inventory
    calls=set().union(*inventory.values())
    bridge=(src/'k.rs').read_text()
    assert calls and all('pub fn '+name+'(' in bridge for name in calls)
    special={'ps_root','ps_check_binding','ps_scratch','ps_bounds','ps_project'}
    direct={'ps_invalid_order','ps_invalid_hit','ps_invalidate','ps_walk_fan','ps_change_slots'}
    assert direct<=set(evidence['ordered_index']['owner_skips'])
    direct.update(evidence['ordered_index']['entry_skips'])
    assert special|direct<=calls
    entries=calls-special-direct
    targets=json.loads(Path(__file__).with_name('skip_targets.json').read_text())
    assert targets.keys()<=entries, 'missing an adapter call with a recorded witness'
    for entry in sorted(entries):
        binaries=[probe] if entry in ('ps_persistent','ps_ground') else list(reversed(paths))
        # Start with one named witness. New calls and misses fall back
        # to both whole suites, each already checked without a bypass.
        attempts=[(p,targets[entry]) for p in binaries] if entry in targets else []
        for path,target in attempts+[(p,None) for p in binaries]:
            p=execute(path,entry,target)
            failures=re.findall(r'^test (.+?) \.\.\. FAILED',p.stdout,re.M)
            if p.returncode==101 and failures:
                evidence['skip'][entry]=dict(binary=Path(path).name,exit=p.returncode,failed=failures)
                break
        if entry not in evidence['skip']:
            evidence['skip'][entry]=dict(failed=[])
    assert all(row['failed'] for row in evidence['skip'].values()), [entry for entry,row in evidence['skip'].items() if not row['failed']]

def ground_probe(game,log):
    # Use the actual trait defaults from both trees, with a zero-sized
    # substitute for the unused private key. No solver or world is needed.
    work=log.parent
    def methods(tree):
        src=(tree/'physics/sources/src/hooks.rs').read_text()
        return '\n'.join(re.search(r'fn '+name+r'\([^)]*\) -> bool \{[^}]*\}',src)[0] for name in ('pending','persistent'))
    original=methods(Path(os.environ['RUST_TREE']).resolve()/'game')
    adapted=methods(game)
    src=game/'physics/sources/src/k.rs'
    driver=work/'ordinary_probe.rs'
    driver.write_text(f'''
        #![allow(dead_code)]
        #[path="{src.as_posix()}"] mod ps;
        type ManifoldKey=();
        struct Stock;
        struct Adapted;
        impl Stock {{ {original} }}
        impl Adapted {{ {adapted} }}
        #[test] fn ordinary_pending(){{assert_eq!(Adapted.pending(),Stock.pending());}}
        #[test] fn ordinary_persistent(){{assert_eq!(Adapted.persistent(()),Stock.persistent(()));}}
    ''')
    binary=work/'ordinary_probe'
    subprocess.run(['rustc','--edition=2021','--test',driver,'-L',os.environ['PS_LIB'],'-lstatic=ps','-o',binary],check=True,cwd=work)
    return str(binary)
