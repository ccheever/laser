"""Install just the schedule adapter in the disposable workspace."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
tree = Path(sys.argv[1])
k = Path(sys.argv[2]).resolve()
binding = k / sys.argv[3] / 'admission.rs'
tool = k / 'constants'
subprocess.run(['rustc', '--edition=2021', here / 'constants.rs', '-L', k, '-lstatic=schedule',
                '-o', tool], env=dict(os.environ, LOOP_ABI=str(binding)), check=True)
folder = tree / 'loop/src/hourly'
with (folder / 'constants.rs').open('w') as stream:
    subprocess.run([tool], check=True, stdout=stream)
shutil.copyfile(binding, folder / 'admission.rs')
src = folder / 'schedule.rs'
orig = src.read_text()
job = orig[orig.index('#[derive(Clone)]'):orig.index('/// The private')]
pools = orig[orig.index('#[derive(Clone, Copy'):orig.index('impl Default for Pools')]
adapter = (here / 'schedule.rs').read_text()
# Test only. Prove that returning early instead of forwarding breaks the check.
for name, refusal in [('defaults', '[0; 9]'), ('limit', 'None'), ('slots', '0'),
                      ('reserved_simulator_slots', 'None'), ('next_counted', 'None'),
                      ('publisher_dependencies', 'Vec::new()')]:
    offset = adapter.index('{', adapter.index('fn ' + name)) + 1
    adapter = adapter[:offset] + f'''
    #[cfg(test)]
    if std::env::var("LOOP_BYPASS").as_deref() == Ok("{name}") {{ return {refusal} }}
''' + adapter[offset:]
src.write_text(job + pools + adapter + '\n' + (here / 'contract.rs').read_text())
build = tree / 'loop/build.rs'
build.write_text(build.read_text().replace('fn main() {', f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={k}");
    println!("cargo:rustc-link-lib=static=schedule");'''))
