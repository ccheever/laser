"""Install only generated bindings and forwarding code in a scratch overlay."""
import shutil
import subprocess
from pathlib import Path

def check_exports(native):
    # Some linkers warn and select one of several copies. Require one
    # definition per generated symbol before handing the archives to Cargo.
    exports = {}
    for lib in sorted(native.glob('*.a')):
        listing = subprocess.check_output(['nm', '-g', lib], text=True)
        for line in listing.splitlines():
            words = line.split()
            if len(words) < 3 or words[-2] != 'T':
                continue
            name = words[-1].lstrip('_')
            if name.startswith('laser_'):
                assert name not in exports, (name, exports.get(name), lib.name)
                exports[name] = lib.name
    assert exports
    print('Unique K exports', len(exports), flush=True)

def overlay(rust, abi, work):
    dst = work/'overlay'
    shutil.copytree(rust, dst, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
    grid = dst/'layout/grid'
    original = (rust/'layout/grid/src/named_lines.rs').read_text()
    tests = original[original.index('#[cfg(test)]'):]
    (grid/'src/named_lines.rs').write_text(Path('oracle/adapter/named_lines.rs').read_text()+'\n'+tests)
    assert (grid/'src/named_lines.rs').read_text().endswith(tests)
    for crate in ('layout/grid','layout/block'):
        for path in (rust/crate/'tests').rglob('*.rs'):
            assert path.read_bytes()==(dst/path.relative_to(rust)).read_bytes()
    # A separate generated crate keeps forbid(unsafe_code) on the grid adapter.
    native = grid/'bindings'
    native.mkdir(exist_ok=True)
    (native/'Cargo.toml').write_text('[package]\nname="gd-native"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (native/'lib.rs').write_text('#![no_std]\n'+(abi/'names.rs').read_text())
    shutil.copyfile(abi/'libgd.a',native/'libgd.a')
    (native/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-changed=libgd.a");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=gd");
}
''')
    if (abi/'geo.rs').exists():
        shutil.copyfile('geometry/oracle/adapter/style.rs',grid/'src/style.rs')
        from runpy import run_path
        run_path('geometry/oracle/install.py')['install'](grid)
    if (abi/'place.rs').exists():
        from runpy import run_path
        run_path('place/oracle/install.py')['install'](grid,'gd_native::place')
        adapter=Path('place/oracle/adapter/repeat.rs').read_text()
        assert adapter.count('use gd_place as k;')==1
        (grid/'src/repeat.rs').write_text(adapter.replace('use gd_place as k;', 'use gd_native::place as k;'))
    if (abi/'tracks.rs').exists():
        from runpy import run_path
        run_path('tracks/oracle/instrument.py')['expose'](dst)
        adapter='\n'.join(Path('tracks/oracle',name).read_text() for name in ('format.rs','adapter/tracks.rs'))
        assert adapter.count('use gd_tracks::{ffi as k, session::host::Session};')==1
        adapter=adapter.replace('use gd_tracks::{ffi as k, session::host::Session};',
                                'use gd_native::{tracks::ffi as k, session::host::Session};')
        (grid/'src/tracks.rs').write_text(adapter)
    if (abi/'sizing.rs').exists():
        adapter=Path('sizing/oracle/adapter/sizing.rs').read_text()
        assert adapter.count('use gd_sizing::host::Session;')==1
        (grid/'src/sizing.rs').write_text(adapter.replace('use gd_sizing::host::Session;', 'use gd_native::sizing::host::Session;'))
    if (abi/'lanes.rs').exists():
        from runpy import run_path
        run_path('lanes/oracle/install.py')['install'](grid)
    if (abi/'support.rs').exists():
        from runpy import run_path
        run_path('support/oracle/install.py')['install'](grid)
    if (abi/'updates.rs').exists():
        assert (abi/'lanes.rs').exists() and (abi/'support.rs').exists()
        shutil.copyfile('lane_updates/oracle/adapter/incremental.rs',grid/'src/lanes/incremental.rs')
    if (abi/'patch.rs').exists():
        from runpy import run_path
        run_path('patch/oracle/install.py')['install'](grid)
    if (abi/'position.rs').exists():
        from runpy import run_path
        run_path('position/oracle/install.py')['install'](grid)
    if (abi/'simple.rs').exists():
        from runpy import run_path
        assert (abi/'support.rs').exists()
        run_path('simple/oracle/install.py')['install'](grid,joined=True)
    if (abi/'frame.rs').exists():
        from runpy import run_path
        run_path('frame/oracle/install.py')['install'](grid)
        import seams
        seams.install(grid/'src')
    for module in ('baselines','walk','frame','simple','position','patch','updates','geo','place','cells','tracks','session','sizing','support','holds','lanes','waterfall'):
        if not (abi/(module+'.rs')).exists():
            continue
        for name in (module+'.rs','lib'+module+'.a'):
            shutil.copyfile(abi/name,native/name)
        with (native/'lib.rs').open('a') as out:
            out.write(f'\npub mod {module};\n')
        script=native/'build.rs'
        link=f'    println!("cargo:rerun-if-changed=lib{module}.a");\n    println!("cargo:rustc-link-lib=static={module}");'
        script.write_text(script.read_text().replace('fn main() {', 'fn main() {\n'+link))
    check_exports(native)
    def replace(path,old,new):
        text = (rust/path).read_text()
        assert text.count(old)==1
        (dst/path).write_text(text.replace(old,new))
    replace('layout/grid/Cargo.toml','[dependencies]', '[dependencies]\ngd-native = { path = "bindings" }')
    key = 'name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace('Cargo.lock',key,'name = "gd-native"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-native",')
    return dst
