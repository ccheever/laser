from pathlib import Path
import subprocess

def run_sweep(work,rust):
    source=(rust/'contract/cli/src/rust.rs').read_text()
    helpers=source[source.index('const KEYWORDS:'):source.index('pub(crate) fn check_fields')]
    (work/'sweep.rs').write_text(Path('oracle/sweep.rs').read_text()+helpers)
    subprocess.run(['rustc','-O','-Awarnings','--edition=2024','sweep.rs','-L','.','-lstatic=emit','-o','sweep'],cwd=work,check=True)
    return subprocess.check_output(['./sweep'],cwd=work,text=True)
