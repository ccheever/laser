"""Build the lead's session graph without changing any test file."""
from pathlib import Path
import os
import shutil

from schema import imported_owner
from session.oracle.source import implementation, timer_owner, live_owner
from session.oracle.adapter.overlay import install

ROOT = Path(__file__).resolve().parents[2]
OWNERS = [('timer', 'CpTimerStore', 'cpt_'), ('live', 'CpLiveStore', 'cpl_'),
          ('session', 'CpSession', 'cps_')]


def build(work, run, laser):
    # The lead assembles the mounted-site table from core-regions. Its
    # source paths and Rust wrapper are both relative to the crate root.
    previous = Path.cwd()
    try:
        os.chdir(ROOT)
        import regions
        regions.build(work, run, laser)
    finally:
        os.chdir(previous)
    types = ROOT / 'types.lsrk'
    shutil.copyfile(types, work / types.name)
    session = imported_owner(implementation(), types) + (ROOT / 'session/owner.lsrk').read_text()
    for (stem, owner, prefix), source in zip(OWNERS, [timer_owner(), live_owner(), session]):
        print('Building', owner, flush=True)
        path = stem + '.lsrk'
        (work / path).write_text(source)
        abi = stem + '_abi'
        run(1, laser, "build", path, "--release", "--lean", "--owner", owner,
            "--symbol-prefix", prefix, "--emit-abi", abi, "--static-lib", f"{abi}/lib{stem}.a")


def copy_tree(rust, work):
    dest = work / 'overlay'
    skip = shutil.ignore_patterns(".git", "target", "node_modules")
    def exclude(parent, names):
        return skip(parent, names) | {n for n in names if (Path(parent) / n).resolve() == work}
    shutil.copytree(rust, dest, symlinks=True, ignore=exclude)
    return dest


def adapt(dest):
    crate = dest / 'engine/core-plan'
    install(crate)
    path = crate / 'build.rs'
    text = path.read_text()
    marker = 'fn main() {'
    assert text.count(marker) == 1
    lines = [marker]
    for name, _, _ in OWNERS:
        key = name.upper() + '_ABI'
        lines.append(f'''
    println!("cargo:rerun-if-env-changed={key}");
    let abi = std::env::var("{key}").unwrap();
    println!("cargo:rustc-link-search=native={{abi}}");
    println!("cargo:rustc-link-lib=static={name}");
    println!("cargo:rerun-if-changed={{abi}}/lib{name}.a");
    std::fs::copy(std::path::Path::new(&abi).join("{name}.rs"),
        std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("{name}.rs")).unwrap();''')
    path.write_text(text.replace(marker, '\n'.join(lines)))
    return dest
