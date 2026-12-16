"""Mount the existing K owners together, retaining all original Rust assertions."""
import os
from pathlib import Path
import shutil
import sys
import contextlib

from integrate import overlay
import regions
from schema import imported_owner
from trace import join
from session.oracle.source import implementation, timer_owner, live_owner
from observe import events, replace, PORT


@contextlib.contextmanager
def list_directory():
    sys.path.insert(0, str(PORT / 'lists/oracle'))
    os.chdir(PORT / 'lists')
    try:
        yield
    finally:
        os.chdir(PORT)
        sys.path.pop(0)


def index(work, run, laser):
    shutil.copyfile('types.lsrk', work / 'types.lsrk')
    (work / 'idx.lsrk').write_text(imported_owner(join()) + Path('index/owner.lsrk').read_text())
    run(1, laser, 'build', 'idx.lsrk', '--release', '--lean', '--owner', 'CpSizeIndex',
        '--emit-abi', 'abi', '--static-lib', 'abi/libcpindex.a')


def libraries(work, run, laser):
    index(work, run, laser)
    with list_directory():
        from source import source
        (work / 'lists.lsrk').write_text(source())
    run(1, laser, 'build', 'lists.lsrk', '--release', '--lean', '--symbol-prefix', 'cpw_',
        '--emit-abi', 'lists_abi', '--static-lib', 'lists_abi/libcplists.a')
    for name, owner, prefix, body in [
            ('timer', 'CpTimerStore', 'cpt_', timer_owner()),
            ('live', 'CpLiveStore', 'cpl_', live_owner()),
            ('session', 'CpSession', 'cps_', imported_owner(implementation()) + Path('session/owner.lsrk').read_text())]:
        (work / (name + '.lsrk')).write_text(body)
        run(1, laser, 'build', name + '.lsrk', '--release', '--lean', '--owner', owner,
            '--symbol-prefix', prefix, '--emit-abi', name + '_abi',
            '--static-lib', f'{name}_abi/lib{name}.a')
    regions.build(work, run, laser)


def install_adapter(work, rust, target):
    dest = work / 'adapted'
    if dest.exists():
        shutil.rmtree(dest)
    overlay(rust, dest, target)
    src = dest / 'engine/core-plan/src'
    with list_directory():
        from overlay import adapt
        adapt(src, work)
    events(src)
    # Check that every fixture crosses its expected K boundary. Each
    # bypass is active only in a separate negative-control process.
    for file, entry, name, early in [
        ('lists/index/geometry.rs', '        let status = self\n            .owner\n            .borrow_mut()\n            .window(',
         'window', 'return Err(IndexError::InvalidGeometry);'),
        ('lists.rs', '            let n = k::cp_lists_query(',
         'inspect', 'return vec![0];'),
        ('state/port.rs', '        assert_eq!(self.call(0, &mut msg), 0);',
         'launch', 'return false;')]:
        predicate = 'op == 9 && ' if name == 'inspect' else ''
        replace(src / file, entry, f'''
        if {predicate}crate::cp_window_cases_skip("{name}") {{ {early} }}
''' + entry)
    with (src / 'lib.rs').open('a') as f:
        f.write((Path(__file__).parent / 'marker.rs').read_text())
    return dest


def environment(work):
    env = dict(os.environ, CP_LIST_ABI=str(work/'lists_abi'), INDEX_ABI=str(work/'abi'),
               CARGO_PROFILE_TEST_DEBUG='0', CARGO_TARGET_DIR=str(work / 'adapted-target'))
    for name in ['timer', 'live', 'session']:
        env[name.upper() + '_ABI'] = str(work / (name + '_abi'))
    regions.configure(env, work / 'regions_abi')
    return env
