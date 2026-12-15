"""Keep the default SDK unless the installed linker rejects its TAPI format."""
import os, re, shutil, subprocess
from pathlib import Path

probe = Path(os.environ['SCHEMA_SCRATCH']) / 'link_probe.lsrk'
probe.write_text('pub fn test_probe() -> bool:\n  return true\n')

def test(sdk=None):
    env = os.environ.copy()
    if sdk:
        env['SDKROOT'] = str(sdk)
    return subprocess.run([env['LASER'], 'test', probe, '--json'], cwd=probe.parent,
                          env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)

default = test()
if default.returncode == 0:
    raise SystemExit(0)
if 'TAPI' not in default.stdout:
    raise SystemExit(default.stdout)
# Look beside both the active SDK and SDKs registered by Command Line Tools.
directories = set()
for name in re.findall(r'TAPI file at (.+?\.sdk)/', default.stdout):
    directories.add(Path(name).parent)
if shutil.which('pkgutil'):
    files = subprocess.run(['pkgutil', '--files', 'com.apple.pkg.CLTools_macOS_SDK'],
                           text=True, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    for name in files.stdout.splitlines():
        if name.endswith('.sdk'):
            directories.add((Path(Path.cwd().anchor) / name).parent)
candidates = {p.resolve() for parent in directories for p in parent.glob('*.sdk')}
for sdk in sorted(candidates, reverse=True):
    if test(sdk).returncode == 0:
        print(sdk)
        break
else:
    raise SystemExit(default.stdout)
