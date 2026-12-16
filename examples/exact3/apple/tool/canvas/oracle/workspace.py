"""Keep source, tests and target/lane writes inside the private build root."""
import os
from pathlib import Path
import shutil
import subprocess


def workspace(work, rust):
    dst = work/'workspace'
    if dst.exists():
        if (dst/'.canvas-reference').read_text() != os.environ['EXACT3_PIN']:
            raise RuntimeError('use a separate target directory for each Rust pin')
    else:
        def exclude(folder, names):
            if Path(folder) == rust:
                return {'.git', 'target'} | {n for n in names if work.is_relative_to(rust/n)}
            return set()
        shutil.copytree(rust,dst,ignore=exclude,symlinks=True)
        (dst/'.canvas-reference').write_text(os.environ['EXACT3_PIN'])
    if not (dst/'.git').exists():
        subprocess.run(['git','init','-q'],cwd=dst,check=True)
    return dst


if __name__ == '__main__':
    workspace(Path(os.environ['CARGO_TARGET_DIR'])/'canvas-work', Path(os.environ['LANE_ROOT'])/'rust')
