import os,shutil
from pathlib import Path

def stage():
    base=Path(os.environ['S'])
    rust=Path(os.environ['RUST_TREE'])/'gpu/vulkan'
    for mode in ['stock','overlay']:
     d=base/mode
     (d/'src').mkdir(exist_ok=True,parents=True)
     (d/'tests/support').mkdir(exist_ok=True,parents=True)
     for file in ['kept.rs','thread_join.rs']:
      shutil.copyfile((rust/'src' if mode=='stock' else Path('oracle/adapter'))/file,d/'src'/file)
     shutil.copyfile(rust/'tests/support/kept_tests.rs',d/'tests/support/kept_tests.rs')
     shutil.copyfile(rust/'injected-tests',d/'injected-tests')
     tr=(rust/'tests/support/trace.rs').read_text().split('pub(super) fn injected()')[1].split('\n}')[0]
     (d/'tests/support/trace.rs').write_text('pub(super) fn injected()'+tr+'\n}\n')
     warmth=(rust/'src/presentation_mode.rs').read_text().split('/// Selects presentation state')[0]
     raw=(rust/'src/presentation_mode.rs').read_text().split('    impl Warmth for AtomicUsize')[1].split('\n    }')[0]
     bound=next(l for l in (rust/'src/present.rs').read_text().splitlines() if 'const BOUND:' in l)
     (d/'src/lib.rs').write_text('''#![allow(dead_code)]
    mod thread_join;
    mod kept;
    mod presentation_mode {
    use std::sync::atomic::{AtomicUsize,Ordering};
    '''+warmth+'    impl Warmth for AtomicUsize'+raw+'\n    }\n}\nmod present {use std::time::Duration;\n'+bound+'\n}\n#[path="../tests/support/trace.rs"] mod trace;\n')
     with (d/'src/lib.rs').open("a") as f:
      f.write(Path("oracle/harvest.rs").read_text())
