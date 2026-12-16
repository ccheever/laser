"""Use the environment's SDK, or an installed Command Line Tools SDK for LLD."""
import os, platform, re, shutil, subprocess
from pathlib import Path

def native_environment():
    env=os.environ.copy()
    if platform.system()!='Darwin': return env
    sdk=env.get('AT_SDKROOT')
    if not sdk and shutil.which('pkgutil'):
        # Discover installed SDKs from package receipts. Some linkers cannot
        # parse the newest .tbd files bundled with Xcode.
        def pkg(*args):
            return subprocess.run(['pkgutil',*args],text=True,capture_output=True).stdout
        options=[]
        for package in pkg('--pkgs').splitlines():
            if '.CLTools_SDK_macOS' not in package: continue
            location=re.search(r'^location: (.+)$',pkg('--pkg-info',package),re.M)
            if not location: continue
            for line in pkg('--files',package).splitlines():
                if re.search(r'SDKs/MacOSX\d+\.\d+\.sdk$',line):
                    path=Path(location[1])/line
                    if path.is_dir(): options.append(path)
        if options: sdk=str(sorted(options)[0])
    if sdk: env.update(SDKROOT=sdk,CLANG_NO_DEFAULT_CONFIG='1')
    return env
