"""Compare the K owners with unmodified functions from the pinned Rust sources."""
import os, shutil, subprocess
from pathlib import Path

def check(root, folder):
    folder.mkdir(parents=True, exist_ok=True)
    rust = Path(os.environ['RUST_TREE'])
    lib = (rust/'apple/src/lib.rs').read_text()
    win = (rust/'apple/src/window.rs').read_text()
    api = (rust/'engine/api/src/lib.rs').read_text()
    def part(source, begin, end):
        start = source.index(begin)
        return source[start:source.index(end, start)]
    original = [
        part(lib, 'enum TurnRetention {', 'impl TurnRetention'),
        'struct Turns { turns: TurnRetention }\nimpl Turns {',
        part(lib, '    pub fn keep_turns(', '    pub fn record('), '}',
        part(win, 'pub(crate) struct WakeBox {', '#[doc(hidden)]'),
        part(api, 'pub enum WindowIntent {', '\n#[derive('),
        part(win, 'pub unsafe fn write_window_intent_out(', '#[doc(hidden)]')]
    (folder/'original.rs').write_text('\n'.join(original))
    for path in ['types.lsrk','shared/sessions.lsrk','shared/windows.lsrk','shared/wakes.lsrk',
                 'shared/hooks.lsrk','oracle/storage.lsrk','oracle/storage.rs']:
        shutil.copyfile(root/path, folder/Path(path).name)
    subprocess.run([os.environ['LASER'],'build','storage.lsrk','--release','--lean',
                    '--emit-abi','abi','--static-lib','./libstorage.a'],cwd=folder,check=True)
    subprocess.run(['rustc','--edition=2021','--cfg','exact_core_product','storage.rs',
                    '-Lnative=.','-lstatic=storage','-o','compare'],cwd=folder,check=True)
    counts = subprocess.check_output(['./compare'], cwd=folder, text=True).split()
    assert counts == ['6561','25','132']
    return dict(zip(('turn_traces','window_intents','wake_lifetimes'),map(int,counts)))

if __name__ == '__main__':
    print(check(Path.cwd(), Path(os.environ['CARGO_TARGET_DIR'])/'apple-shared'/'storage'))
