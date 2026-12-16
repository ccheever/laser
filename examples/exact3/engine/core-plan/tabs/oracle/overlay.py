from pathlib import Path
import os, shutil, subprocess

here = Path(__file__).resolve().parent
crate = Path('engine/core-plan')

def sub(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)

def write(path, data):
    if not path.exists() or path.read_text()!=data: path.write_text(data)

def prepare(rust, work, mode):
    tree = work / mode
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True,
                        ignore=shutil.ignore_patterns('target','.git','node_modules'))
    src = tree / crate / 'src'
    upstream = rust / crate / 'src'
    code = (upstream / 'tabs.rs').read_text()
    code += '\nmod bridge { include!("view.rs"); }\n'
    view=(here/'adapter/view.rs').read_text()
    code+='\nmod projection { include!("facts_view.rs"); }\n'
    write(src/'facts_view.rs',(here/'adapter/facts.rs').read_text())
    if mode == 'capture':
        from observe import observe_facts, observe_mounted
        code=observe_mounted(observe_facts(code))
        from observe import observe_windows
        write(src/'tabs/windows.rs',observe_windows((upstream/'tabs/windows.rs').read_text()))
        code = sub(code, 'fn to_open(&self)', 'fn rust_open(&self)')
        code = sub(code,'pub(crate) fn panel_sites(p: &Plan) -> Vec<u32> {','''pub(crate) fn panel_sites(p: &Plan) -> Vec<u32> {
    let answer=reference_sites(p);
    trace::sites(p, &answer);
    answer
}
fn reference_sites(p: &Plan) -> Vec<u32> {''')
        code = sub(code,'(panel_sites(p).into_iter())','(reference_sites(p).into_iter())')
        code += '\nmod trace { include!("trace.rs"); }\n'
        write(src/'trace.rs',(here/'trace.rs').read_text())
    else:
        from adapt import install
        code = install(code, upstream, src)
        view+=(here/'adapter/scan.rs').read_text()
    write(src/'view.rs',view)
    write(src/'tabs.rs',code)
    assert (src/'tabs_tests.rs').read_bytes() == (upstream/'tabs_tests.rs').read_bytes()
    return tree

def capture(rust, work):
    tree = prepare(rust, work, 'capture')
    trace = work/'trace.jsonl'
    trace.unlink(missing_ok=True)
    cmd = 'cargo test --offline --locked -p exact-core-plan --lib tabs:: -- --test-threads=1'.split()
    env = dict(os.environ, CP_TABS_TRACE=str(trace), CARGO_PROFILE_TEST_DEBUG='0',
               CARGO_TARGET_DIR=str(work/'capture-target'))
    log = work/'capture.log'
    with log.open('w') as output:
        r = subprocess.run(cmd, cwd=tree, env=env, stdout=output, stderr=subprocess.STDOUT)
    print(log.read_text()[-1200:], flush=True)
    r.check_returncode()
    return cmd, trace, log

if __name__=='__main__':
    capture(Path(os.environ['RUST_TREE']), Path(os.environ['CARGO_TARGET_DIR'])/'cp_tabs')
