"""Replay one independent emitter after kmutate has copied the implementation."""
from pathlib import Path
import os
import sys
import subprocess
import tempfile
from replay import tests

name = sys.argv[1]
cases = []
for case in tests(core=True):
    if name == 'config' and ('mac_name_case' in case or 'test_mac_invalid_utf8' in case):
        cases.append(case)
    elif name == 'bytes' and 'test_mac_' in case and 'name_case' not in case and 'test_mac_links' not in case:
        cases.append(case)
    elif f'test_mac_{name}_' in case or (name == 'launch' and 'test_mac_valid_' in case):
        cases.append(case)
if name in ("launch","updates"):
    cases.extend("pub fn "+part for part in Path("oracle/protocol.lsrk").read_text().split("pub fn ")[1:] if part.startswith(f"test_mac_{name}_"))
with tempfile.TemporaryDirectory() as tmp:
    from vendor import policy
    code = [policy(), Path('vendor/base/text.lsrk').read_text(), Path('bytes.lsrk').read_text()]
    if name=='config':code.append(Path('config.lsrk').read_text())
    for stem in ['calls','updates','native_views','reader','launch']:
        if name in [stem, 'bytes']:
            code.append(Path(stem+'.lsrk').read_text())
    assert cases
    path = Path(tmp) / 'sweep.lsrk'
    path.write_text('\n'.join(code + cases))
    env = os.environ.copy()
    if 'MAC_TEST_SDK' in env:
        env['SDKROOT'] = env['MAC_TEST_SDK']
    sys.exit(subprocess.run([env['LASER'], 'test', path], env=env).returncode)
