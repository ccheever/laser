"""Use the rows and data groups' published owners in the same disposable tree."""
import contextlib
import os
from pathlib import Path
import shutil
import subprocess
import sys

from observe import PORT, replace


@contextlib.contextmanager
def directory(group):
    os.chdir(PORT / group)
    sys.path.insert(0, str(Path.cwd() / 'oracle'))
    try:
        yield
    finally:
        sys.path.pop(0)
        os.chdir(PORT)


def libraries(work, run, laser):
    rows = work / 'rows_lib'
    rows.mkdir(exist_ok=True)
    with directory('rows'):
        from rows.oracle.source import source
        (rows / 'rows.lsrk').write_text(source())
    run(1, laser, 'build', 'rows.lsrk', '--release', '--lean', '--symbol-prefix', 'cpw_rows_',
        '--emit-abi', 'abi', '--static-lib', 'abi/libcprows.a', cwd=rows)

    data = work / 'data_lib'
    data.mkdir(exist_ok=True)
    with directory('data'):
        from data.oracle.source import implementation
        (data / 'cpdata.lsrk').write_text(implementation())
        journal = Path('terminal_reload.lsrk').read_text().splitlines()[0] + '\n'
        journal += Path('journal.lsrk').read_text() + Path('owner.lsrk').read_text()
        (data / 'journal.lsrk').write_text(journal)
    run(1, laser, 'build', 'journal.lsrk', '--release', '--lean', '--owner', 'CpDataJournal',
        '--symbol-prefix', 'cp_data_journal_', '--emit-abi', 'journal', '--static-lib',
        'journal/libjournal.a', cwd=data)
    run(1, laser, 'build', 'cpdata.lsrk', '--release', '--lean', '--symbol-prefix', 'cpw_data_',
        '--emit-abi', 'abi', '--static-lib', 'abi/libcpdata.a', cwd=data)


def install(work, dest, rust):
    from rows.oracle.adapter.overlay import body, replace as substitute
    from rows.oracle.adapter.turn import turn
    src = dest / 'engine/core-plan/src'
    state = src / 'state'
    # Use the rows adapter's turn dispatch with the session's existing
    # typed Kept storage. Its standalone batch and payload owners each
    # allocate a second store per retained row in this combined build.
    rows = state / 'rows.rs'
    raw = rows.read_text()
    projected = turn(raw, body, substitute)
    end = '                if let Ok(forest) = crate::links::forest(program.program)'
    first = '        if !subject_changed || items.is_some() {'
    entry = '        let route=abi::cp_rows_turn('
    assert raw.count(first) == projected.count(entry) == 1
    old = raw[raw.index(first):raw.index(end, raw.index(first))]
    new = projected[projected.index(entry):projected.index(end, projected.index(entry))]
    replace(rows, old, new)
    with rows.open('a') as out:
        out.write('\n#[allow(dead_code,unused_imports)] pub(super) mod abi {include!(concat!(env!("CP_ROWS_ABI"),"/rows.rs"));}\n')
    replace(src.parent / 'build.rs', 'fn main() {', '''fn main() {
    let dir = env!("CP_ROWS_ABI");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=cprows");
    println!("cargo:rerun-if-changed={dir}/libcprows.a");
    println!("cargo:rerun-if-changed={dir}/rows.rs");''')
    source = PORT / 'rows/oracle/adapter'
    (state / 'append.rs').write_text((source/'append.rs').read_text() + (source/'project.rs').read_text())
    replace(src / 'state/append.rs', 'state.derives.get(id.0 as usize)?.as_ref()?',
            'state.session_port.as_ref()?.derived(id.0)?')

    # Stage data against its original source. Retain the session versions
    # of guards and terminal reload, and the accumulated build bindings.
    tmp = work / 'data_stage'
    if tmp.exists():
        shutil.rmtree(tmp)
    root = tmp / 'adapted'
    crate = Path('engine/core-plan')
    (root / crate / 'src/state').mkdir(parents=True)
    shutil.copyfile(rust / 'Cargo.lock', root / 'Cargo.lock')
    subprocess.run([sys.executable, '-B', '-c', 'from adapter.overlay import prepare; prepare()'],
                   cwd=PORT / 'data', check=True,
                   env=dict(os.environ, RUST_TREE=str(rust), TMPDIR=str(tmp), PYTHONPATH='oracle'))
    lib = crate / 'src/lib.rs'
    original = (rust / lib).read_text()
    extended = (root / lib).read_text()
    assert extended.startswith(original)
    with (dest / lib).open('a') as out:
        out.write(extended[len(original):])
    build = crate / 'build.rs'
    before, after = (rust / build).read_text().split('fn main() {')
    combined = (root / build).read_text()
    assert combined.startswith(before) and combined.endswith(after)
    replace(dest / build, 'fn main() {', combined[len(before):-len(after)])
    for name in ('delivered', 'scheduled', 'data'):
        path = crate / f'src/state/{name}.rs'
        shutil.copyfile(root / path, dest / path)
    # Retain site 1, the read loan, guard view and change slot from session.
    data = src / 'state/data.rs'
    replace(data, 'let link = ffi::cp_data_ask(state.data.is_some(),u32::from(state.run.is_some()))',
            'let callback=match state.run.select(1) { Ok(Some(f))=>Some(f), Err(8)=>None, _=>panic!("invalid data evaluator") };\n    let link = ffi::cp_data_ask(state.data.is_some(),u32::from(callback.is_some()))')
    replace(data, 'state.run.unwrap(),', 'callback.unwrap(),')
    replace(data, 'let reads = scope.reads;', 'let reads = scope.reads.finish();')
    replace(data, 'state.settled_guard_resources.insert(resource);',
            'state.session_port.as_ref().unwrap().guard_view().insert(resource)\n                .map_err(|e| format!("resource {resource}: {e:?}"))?;')
    for original, mounted in [('let old_key = state.change_key;', 'let old_key = state.session_port.as_ref().unwrap().change();'),
                              ('state.change_key = Some(at);', 'state.session_port.as_ref().unwrap().set_change(Some(at));'),
                              ('state.change_key = old_key;', 'state.session_port.as_ref().unwrap().set_change(old_key);')]:
        replace(data, original, mounted)
