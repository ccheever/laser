"""Inject a returned default at individual K call sites, after the real run."""
import os, re, subprocess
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
    def execute(path,entry):
        return subprocess.run([path,'--test-threads=1'],cwd=game,env=dict(os.environ,PS_SKIP=entry),
                 stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    for path in [*paths,probe]:
        p=execute(path,'')
        assert p.returncode==0 and 'test result: ok.' in p.stdout
    for entry in ('ps_handle','ps_tag','ps_failure','ps_open','ps_answer','ps_settle','ps_install','ps_tick','ps_register','ps_kernel','ps_empty','ps_ends','ps_persistent','ps_depth','ps_ground',
                  'ps_begin','ps_revise','ps_publish','ps_order','ps_lookup','ps_field','ps_saved_step','ps_intern','ps_valid',
                  'ps_frontier','ps_travel','ps_travel_bound','ps_reverse','ps_reverse_picks','ps_add_polygon','ps_directions',
                  'ps_feature','ps_tile','ps_pair_index','ps_pair_swaps','ps_first','ps_lowest','ps_unique'):
        for path in ([probe,*reversed(paths)] if entry in ('ps_persistent','ps_ground') else reversed(paths)):
            p=execute(path,entry)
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
