"""Run dedicated native size and refusal tests after check.sh k."""
import shutil
import subprocess
from check import work, here, source, digest, laser, initial, require_unchanged
assert digest(source())==digest((work/'rows.lsrk').read_text())
assert initial['pins']['laser'] in subprocess.check_output([laser,'--version'],text=True)
shutil.copyfile(here/'limits.rs',work/'limits.rs')
subprocess.run(['rustc','--edition=2024','--test','limits.rs','-O','-L','.','-l','static=rows',
                '-o','limits'],cwd=work,check=True)
subprocess.run(['./limits','--test-threads=1'],cwd=work,check=True)
require_unchanged(initial,'design rows limits')
