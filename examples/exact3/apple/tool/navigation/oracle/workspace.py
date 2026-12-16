from pathlib import Path
import os, shutil, subprocess, csv
root=Path.cwd()
rust=Path(os.environ['RUST_TREE']).resolve()
tree=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'reference'
tool=tree/'apple/tool'
tests=tool/'tests'
cargo=['cargo','test','--offline','--locked','-p','exact-apple-tool']
targets=['--test','navigation','--test','navigation_phase','--test','tab_observation']

def stock():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    if not (tree/'.git').exists(): subprocess.run(['git','init','-q'],cwd=tree,check=True)
    for name in ('src/lib.rs','src/selection.rs'):
        orig=rust/'apple/tool'/name
        if orig.read_bytes()!=(tool/name).read_bytes(): shutil.copyfile(orig,tool/name)
    for name in ('src/at_bridge.rs','src/selection/at_views.rs','build.rs'):
        assert not (rust/'apple/tool'/name).exists()
        (tool/name).unlink(missing_ok=True)
    inventory()

def inventory():
    rows=list(csv.DictReader(open('coverage.csv')))
    assert len(rows)==len(set(r['rust_path'] for r in rows))==18
    for row in rows:
        path=row['rust_path']
        data=(rust/path).read_bytes()
        assert (tree/path).read_bytes()==data and len(data.splitlines())==int(row['rust_lines'])

def harvest(run,work):
    def function(name,signature):
        data=(tests/'navigation'/name).read_text()
        start=data.index(signature)
        return data[start:data.index('\n}',start)+2]+'\n'
    helpers=function('field_turn.rs','fn shown_label')+function('inset_work.rs','fn deltas')+function('painted_margins.rs','fn margin_points')
    helpers+='mod backing {\n'+function('painted_backing.rs','pub(super) fn near')+'}\n'
    helpers+=function('viewport_work.rs','fn source(').replace('fn source(', 'fn viewport_source(')
    (tests/'navigation_private.inc').write_text(helpers+launch_helpers())
    (tests/'navigation_vectors.rs').write_bytes((tests/'navigation_phase.rs').read_bytes()+b'\n'+Path('oracle/harvest.rs').read_bytes())
    dest=work/'answers.jsonl'
    run(*cargo,'--test','navigation_vectors','--','--exact','harvest_navigation',cwd=tree,env=dict(os.environ,NAV_ROWS=str(dest)))
    return dest.read_bytes()

def policy(run,work):
    win=tool/'src/build/window_hooks.rs'
    orig=(rust/'apple/tool/src/build/window_hooks.rs').read_bytes()
    views=Path('../selection/oracle/adapter/views.rs').read_bytes().split(b'// cp_ancestor_nodes')[0]
    views+=b'}\n#[cfg(test)] mod navigation_core { extern crate alloc;\n'+Path('../vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs').read_bytes()
    dest=work/'policy.jsonl'
    try:
        win.write_bytes(orig+b'\n#[cfg(test)] mod navigation_views {\n'+views+b'}\n'+Path('oracle/policy.rs').read_bytes())
        run(*cargo,'--lib','--','navigation_policy_vectors',cwd=tree,env=dict(os.environ,NAV_POLICY=str(dest)))
        return dest.read_bytes()
    finally:
        win.write_bytes(orig)

def launch_helpers():
    import re
    phase=(tests/'navigation_phase.rs').read_text()
    resident=(tests/'tab_observation.rs').read_text()
    modal=(tests/'navigation/modal_sheet_bounds.rs').read_text()
    sim=(tool/'src/simulator.rs').read_text().split('    pub fn start(')[1]
    # Keep the original three argument expressions, stopping at host I/O.
    launch=sim[sim.index('let mut args'):sim.index('let answer =')]
    walk=phase[phase.index('let mut arguments ='):phase.index('let pid = device.start')]
    wire=resident[resident.index('&[\n                "--host-socket"'):].split('],',1)[0]+']'
    inputs=re.findall(r'run_probe\(&mut device, &\w+, (&\[[^\]]*\])\)',modal)
    assert len(inputs)==19
    return '''
    use exact_apple_tool::strings;
    struct Device {id: String}
    struct Bundle {identifier: String}
    impl Device {
        fn arguments(&self, product:&Bundle, arguments:&[&str])->Vec<String> {
    '''+launch+'''args
        }
    }
    fn walk_arguments(name:&String,cold:&str,seed:&str,extra_arguments:&[&str])->Vec<String>{
    '''+walk+'''strings(&arguments) }
    fn resident_arguments(socket:&str, name:&str)->Vec<String>{
        let witness=Path::new(name);
        strings('''+wire+''') }
    const MODAL_ARGS:&[&[&str]]=&['''+','.join(inputs)+'];\n'+Path('oracle/launch.rs').read_text()
