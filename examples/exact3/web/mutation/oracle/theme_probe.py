"""Isolate the window-shape discrepancy in a diagnostic Rust-only workspace."""
from pathlib import Path
from collections import Counter
import json,os,shutil,subprocess
from suites import offline
from repeats import classify

case='window::window_mode_names_tokens_with_incompatible_shapes'
root=Path(os.environ['TMPDIR'])/'theme-probe'
tree=root/'rust'
target=root/'target'
reference=Path(os.environ['RUST_TREE'])

# Track the input of each of the two tuple slots alongside the original
# thread-local cache. Log only stale hits. In the control arm, recompute
# instead of serving such a hit. Neither arm changes a test or calls K.
observe='''
        if slot<2 && plan.theme.len()==1 {
            use std::cell::Cell;
            use std::hash::{Hash,Hasher};
            thread_local! {
                static LAST: Cell<[Option<(PlanAt,u64)>;2]> = const { Cell::new([None;2]) };
            }
            let row=&plan.theme[0];
            if plan.str(row.name)=="shade" && row.slices.len==2 {
                let text=plan.str(plan.theme_slices[row.slices.start as usize+slot].value);
                let mut hash=std::collections::hash_map::DefaultHasher::new();
                text.hash(&mut hash);
                let input=(at,hash.finish());
                LAST.with(|last|{
                    let mut before=last.get();
                    if tables.get(slot).is_some_and(Option::is_some) {
                        if before[slot].is_some_and(|(key,value)| key==at && value!=input.1) {
                            eprintln!("different shade input for cached tuple {slot}");
                            if std::env::var_os("PROBE_REFRESH").is_some() {
                                tables[slot]=None;
                            }
                        }
                    }
                    if tables.get(slot).is_none_or(Option::is_none) {
                        before[slot]=Some(input);
                        last.set(before);
                    }
                });
            }
        }
'''

def build(test='mode_pins',instrument=observe):
    root.mkdir(exist_ok=True)
    if not tree.exists():
        shutil.copytree(reference,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    path=Path('plan/kernel-helpers/src/bridge.rs')
    original=(reference/path).read_text()
    anchor='        if let Some(Some(table)) = tables.get(slot) {'
    assert original.count(anchor)==1
    (tree/path).write_text(original.replace(anchor,instrument+anchor))
    for name in ('web/tests/mode_pins.rs','web/tests/mode-pins/window.rs','web/src/mutation.rs','web/tests/mechanism_matrix.rs'):
        assert (tree/name).read_bytes()==(reference/name).read_bytes()
    cmd=['cargo','test','--offline','--locked','--no-run','--message-format=json',
        '-p','exact-static-web','--test',test]
    env=dict(os.environ,CARGO_TARGET_DIR=str(target),CARGO_PROFILE_TEST_DEBUG='0',CARGO_PROFILE_DEV_DEBUG='0')
    with (root/'cargo.log').open('w') as log:
        result=subprocess.run(offline(cmd),cwd=tree,env=env,stderr=log,capture_output=False,
            stdout=subprocess.PIPE,text=True)
    if result.returncode:raise RuntimeError(result.stdout[-2300:])
    binary,=[r['executable'] for r in map(json.loads,result.stdout.splitlines())
        if r.get('target',{}).get('name')==test and r.get('executable')]
    return binary,cmd

def trials():
    binary,cmd=build()
    data=dict(command=' '.join(cmd),test=case,rust=os.environ['EXACT3_PIN'],rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
    for arm in ('observe','refresh'):
        env=dict(os.environ)
        env.pop('PROBE_REFRESH',None)
        if arm=='refresh':env['PROBE_REFRESH']='1'
        counts=Counter()
        for i in range(100):
            p=subprocess.run(offline([binary,'--exact',case,'--nocapture']),cwd=tree/'web',
                env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (root/f'{arm}-{i}.log').write_text(p.stdout)
            status=classify(p.stdout)
            assert p.returncode==(0 if status=='passed' else 101)
            hit='different shade input for cached tuple' in p.stdout
            counts[('stale hit, ' if hit else 'no stale hit, ')+status]+=1
        data[arm]=dict(counts)
        print(arm,counts,flush=True)
        (root/'result.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__=='__main__':trials()
