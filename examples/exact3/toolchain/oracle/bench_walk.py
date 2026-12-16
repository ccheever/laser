"""Compare one regular-file read on the same live directory and Rust fixture."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

MAIN = """#![allow(unused_imports, dead_code)]
use exact_toolchain::{payload, Component, Refusal, Result};
use std::{path::Path, time::Instant};
mod xtc;
mod bridge;

fn main() {
    let root = std::env::args().nth(1).unwrap();
    let verify = match std::env::args().nth(2).unwrap().as_str() {
        "rust" => payload::verify_directory,
        "k" => bridge::verify_directory,
        _ => unreachable!(),
    };
    let start = Instant::now();
    verify(Component::Core, Path::new(&root), "aarch64-apple-darwin", true).unwrap();
    println!("{}", start.elapsed().as_nanos());
}
"""


def build(work, directory, target):
    directory.mkdir()
    for name in ('Cargo.lock', 'bridge.rs', 'xtc.rs'):
        shutil.copyfile(work/name, directory/name)
    (directory/'Cargo.toml').write_text((work/'Cargo.toml').read_text().replace(
        'name = "xtc-oracle"\npath = "main.rs"', 'name = "xtc-walk"\npath = "main.rs"'))
    (directory/'main.rs').write_text(MAIN)
    subprocess.run(['cargo', 'rustc', '--quiet', '--offline', '--locked', '--release',
                    '--bin', 'xtc-walk', '--', '-L', str(work), '-l', 'static=xtc'],
                   cwd=directory, check=True)
    return shutil.copy2(target/'release/xtc-walk', directory/'walk')


def sample(exe, fixture, which):
    with tempfile.TemporaryFile() as output:
        child = os.fork()
        if child == 0:
            os.dup2(output.fileno(), 1)
            os.execv(exe, [str(exe), str(fixture), which])
        _, status, usage = os.wait4(child, 0)
        assert status == 0
        output.seek(0)
        return [int(output.read()), usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)]


def main():
    target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        work = target/'xtc/payload'
        exe = build(work, root/'current', target)
        arms = dict(rust=(exe, 'rust'), current=(exe, 'k'), control=(exe, 'rust'))
        if len(sys.argv) > 1:
            arms['previous'] = (build(Path(sys.argv[1]).resolve(), root/'previous', target), 'k')
        folder = root/'fixture'
        folder.mkdir()
        with (folder/'notes.txt').open('wb') as f:
            block = b'x'*(1<<20)
            for _ in range(32):
                f.write(block)
        print('One 32 MiB regular file, elapsed ns and process peak RSS bytes')
        for i in range(8):
            order = list(arms)[i%len(arms):]+list(arms)[:i%len(arms)]
            print(json.dumps({name: sample(arms[name][0], folder, arms[name][1]) for name in order}))


if __name__ == '__main__':
    main()
