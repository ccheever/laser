"""Install the landed bridges against one copy of each K implementation."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys
import tempfile

from .engine import replace


def state(src, *, shared=False):
    # Use the group's transforms, but exchange real grant numbers with
    # the K ring. Relative carrier positions are independent of slots.
    # The refusal projection needs the dependency error enums outside tests.
    lib = src / 'lib.rs'
    lib.write_text(replace(lib.read_text(), 'use viewport::{after, layout_refusal, release_room};',
                           'use viewport::{after, layout_refusal};'))
    manifest = src.parent / 'Cargo.toml'
    code = replace(manifest.read_text(), '"dep:exact-core-eval", ', '')
    code = replace(code, 'exact-core-eval = { path = "../core-eval", optional = true }',
                   'exact-core-eval = { path = "../core-eval" }\nexact-core-regions = { path = "../core-regions" }')
    manifest.write_text(code)
    for file, method in [('state', 'state'), ('clock_arm', 'clock')]:
        path = src / (file + '.rs')
        code = subprocess.check_output([
            sys.executable, '-B', '-c',
            "import sys;sys.path[:0]=['oracle','oracle/adapter'];import patch;"
            f"sys.stdout.write(patch.{method}(sys.stdin.read()))"],
            cwd='state', text=True, input=path.read_text())
        assert 'state_k::' in code
        if file == 'clock_arm':
            if shared:
                code = replace(code, 'request:[u64;5],', 'request: ce_bindings::CeClockReader,')
                start = code.index('    fn state_sample(')
                stop = code.index('\n    }', start) + 6
                code = code[:start] + Path('oracle/adapter/clock_sample.rs').read_text() + code[stop:]
            # Clock-floor reads borrow the ring in logical grant order.
            code = code.replace('for item in &self.queue {', 'for item in self.queue.iter() {')
            code = code.replace('use exact_core_plan::MAX_CLOCK;\n', '')
            code = replace(code, 'queue[4+i*10]=i as u64+1;',
                           'queue[4+i*10]=self.queue.at(i as u32).unwrap() as u64+1;')
            code = replace(code, 'assert_eq!(batch[4+i*10],i as u64+1);',
                           'assert_eq!(batch[4+i*10],self.queue.at(0).unwrap() as u64+1);')
        path.write_text(code.replace('state_k::', 'ce_bindings::'))
    for file, module in [('journal', 'values'), ('refusal', 'fault')]:
        base = Path('state/oracle/adapter')
        code = (base / (file + '.rs')).read_text().replace('state_k::', 'ce_bindings::')
        (src / (file + '.rs')).write_text(code)
        (src / file).mkdir(exist_ok=True)
        body = (base / (module + '.rs')).read_text().replace('state_k::', 'ce_bindings::')
        (src / file / (module + '.rs')).write_text(body)


def windows(src, abi):
    # The route group is a separate program with its own entry and
    # storage. Use the same vendored projection driver as the window oracle.
    source = subprocess.check_output([
        sys.executable, '-B', '-c',
        "import sys;sys.path.insert(0,'oracle');import build;print(build.routing())"],
        cwd='windows', text=True)
    driver = abi.parent / 'route.lsrk'
    driver.write_text(source)
    subprocess.run([os.environ['LASER'], 'build', driver, '--lean', '--release',
                    '--symbol-prefix', 'window_route_', '--emit-abi', abi, '--static-lib', abi / 'libroute_k.a'],
                   check=True, stdout=subprocess.DEVNULL)
    bindings = src.parent / 'ce-bindings'
    shutil.copy(abi / 'route.rs', bindings)
    with (bindings / 'lib.rs').open('a') as f:
        f.write('\npub mod route { include!("route.rs"); }\npub use serde_json;\n')
        # Derive the operation IDs from the same K source as the archive.
        ops = re.findall(r'^const CE_WINDOWS_OP_(\w+): u32=(\d+)$',
                         Path('windows/effects.lsrk').read_text(), re.M)
        assert ops and len(ops) == len(set(value for _, value in ops))
        schema = re.search(r'^const CE_NAV_SNAPSHOT_SCHEMA: u32=(\d+)$',
                           Path('windows/snapshot.lsrk').read_text(), re.M)
        f.write(f'pub const NAV_SNAPSHOT_SCHEMA: u32={schema[1]};\npub mod operation {{\n')
        for name, value in ops:
            f.write(f'pub const {name}: u32={value};\n')
        f.write('}\n')
    with (bindings / 'Cargo.toml').open('a') as f:
        f.write('\n[dependencies]\nserde_json = "1"\n')
    build = bindings / 'build.rs'
    build.write_text(replace(build.read_text(), 'fn main() {',
                             'fn main() {\n    println!("cargo:rerun-if-changed={}/libroute_k.a", env!("CE_ABI"));\n    println!("cargo:rustc-link-lib=static=route_k");'))
    lock = src.parents[2] / 'Cargo.lock'
    lock.write_text(replace(lock.read_text(), 'name = "ce-bindings"\nversion = "0.1.0"',
                            'name = "ce-bindings"\nversion = "0.1.0"\ndependencies = ["serde_json"]'))
    (src / 'app').mkdir(exist_ok=True)
    for path in Path('windows/oracle/adapter').glob('*.rs'):
        code = path.read_text().replace('ce_windows::', 'ce_bindings::')
        if path.name == 'app.rs':
            (src / path.name).write_text(code.replace('include!("', 'include!("app/'))
        else:
            (src / 'app' / path.name).write_text(code)


def stage(name, src, abi):
    stock = Path(os.environ['RUST_TREE']).resolve()
    original = stock / 'engine/core-engine/src'
    with tempfile.TemporaryDirectory(dir=abi.parent) as tmp:
        subprocess.run([sys.executable, '-B', Path(__file__).with_name('stage.py').resolve(),
                        stock, tmp, abi], cwd=name, check=True)
        base = Path(tmp) / 'tree/engine/core-engine/src'
        changes = 0
        for file in base.rglob('*.rs'):
            path = file.relative_to(base)
            reference = original / path
            if reference.exists() and file.read_bytes() == reference.read_bytes():
                continue
            target = src / path
            assert not target.exists() or target.read_bytes() == reference.read_bytes(), path
            code = file.read_text().replace('fields_bindings::', 'ce_bindings::')
            code = code.replace('use viewport_k as k;', 'use ce_bindings as k;')
            code = code.replace('ce_native_abi::', 'ce_bindings::')
            code = code.replace('use snapshot_abi::{helpers as key, viewport as vp};',
                                'use ce_bindings as key; use ce_bindings as vp;')
            code = code.replace('snapshot_abi::mount::', 'ce_bindings::mount::')
            code = re.sub(r'\bsnapshot_abi::\w+::', 'ce_bindings::', code)
            code = re.sub(r'use snapshot_abi::(harness|builder) as ', 'use ce_bindings as ', code)
            assert 'snapshot_abi' not in code, path
            target.parent.mkdir(exist_ok=True)
            target.write_text(code)
            changes += 1
        assert changes, name


def mount(package, abi):
    from .landed import link

    def flatten(file):
        body = Path(file).read_text()
        body = re.sub(r'^from .+ import .+\n', '', body, flags=re.M)
        return body.replace('pub fn ', 'fn ').replace('@export_abi\n', '')

    path = abi / 'mount.lsrk'
    files = ['types.lsrk', 'shared/frames.lsrk', 'shared/views.lsrk',
             'shared/projection_store.lsrk', 'snapshot/snapshot.lsrk', 'snapshot/mount.lsrk']
    code = '\n'.join(flatten(file) for file in files)
    path.write_text(code.replace('owner CeProjection:', 'owner CeSnapshotMount:'))
    link(abi, package, 'mount', path, 'ce_snapshot_mount_', 'CeSnapshotMount')


def install(package):
    abi = Path(os.environ['CE_ABI']).resolve()
    src = package / 'src'
    installed = []
    for name in ('state', 'windows', 'fields', 'native', 'snapshot', 'viewport'):
        if Path(name).is_dir():
            if name == 'state':
                state(src, shared=True)
                from . import hooks
                hooks.install(src, replace, drawing=not Path('drawing/oracle/adapter/posted.rs').exists())
            elif name == 'windows':
                windows(src, abi)
            else:
                if name == 'snapshot' and Path('snapshot/mount.lsrk').exists():
                    mount(package, abi)
                stage(name, src, abi)
            installed.append(name)
    for name in ('data', 'routes', 'input', 'projection', 'publish', 'drawing', 'origin', 'inspect'):
        if Path(name, 'oracle/adapter/install.py').exists():
            subprocess.run([sys.executable, '-B', Path(__file__).with_name('landed.py').resolve(),
                            package.resolve(), abi], cwd=name, check=True)
            installed.append(name)
    return installed
