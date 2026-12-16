"""On macOS prefer the configured SDK and probe older installed siblings on link failure."""
import os
from pathlib import Path
import platform
import subprocess


def select(work, laser):
    if platform.system() != 'Darwin' or os.environ.get('SDKROOT'):
        return os.environ.get('SDKROOT')
    current = Path(subprocess.check_output(['xcrun', '--sdk', 'macosx', '--show-sdk-path'],
                                           text=True).strip()).resolve()
    candidates = [current] + sorted(current.parent.glob('MacOSX[0-9]*.sdk'), reverse=True)
    (work / 'sdk.lsrk').write_text('pub fn test_sdk() -> bool:\n\treturn true\n')
    seen = set()
    for path in candidates:
        sdk = str(path.resolve())
        if sdk in seen:
            continue
        seen.add(sdk)
        probe = subprocess.run([laser, 'test', 'sdk.lsrk', '--target=native64',
                                '--native-timeout-ms', '3600000'], cwd=work, text=True,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                               env=dict(os.environ, SDKROOT=sdk))
        if probe.returncode == 0:
            os.environ['SDKROOT'] = sdk
            print('Native SDK', path.name, flush=True)
            return sdk
        print('Native SDK probe failed', path.name, probe.stdout[-650:], flush=True)
    raise RuntimeError('No installed macOS SDK linked the native probe. Set SDKROOT to a compatible SDK.')
