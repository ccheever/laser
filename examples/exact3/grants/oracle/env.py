"""Locate the tool actually selected by the caller. Never infer a lane."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys

def output(*args):
    return subprocess.check_output(args, text=True, stderr=subprocess.DEVNULL).strip()

def compiler():
    pin = os.environ.get("K_PIN") or os.environ.get("LASER_PIN")
    if pin:
        return pin
    laser = Path(shutil.which(os.environ['LASER']) or os.environ['LASER']).resolve(strict=True)
    try:
        top = Path(output('git', '-C', str(laser.parent), 'rev-parse', '--show-toplevel'))
        if (top / 'crates/laser-cli/Cargo.toml').is_file():
            return output('git', '-C', str(top), 'rev-parse', 'HEAD')
    except (FileNotFoundError, subprocess.CalledProcessError):
        pass
    if os.environ.get('KPORT'):
        return (Path(os.environ['KPORT']) / 'compiler-pin').read_text().strip()
    sys.exit("Set LASER_PIN to the build commit when using a detached compiler binary")

def sdk():
    # Some bundled linkers cannot parse the newest system stubs.
    # Use an installed command-line SDK, with no SDK version or path baked in.
    paths = []
    if shutil.which('pkgutil'):
        for package in output('pkgutil', '--pkgs').splitlines():
            if 'CLTools_SDK_macOS' not in package:
                continue
            try:
                info = output('pkgutil', '--pkg-info', package)
                volume = next(x.split(': ',1)[1] for x in info.splitlines() if x.startswith('volume: '))
                for entry in output('pkgutil', '--files', package).splitlines():
                    if entry.endswith('.sdk') and (Path(volume)/entry).is_dir():
                        paths.append(Path(volume)/entry)
                        break
            except (StopIteration, subprocess.CalledProcessError):
                continue
    return min(paths, key=lambda p:p.name) if paths else ''

if __name__ == '__main__':
    if sys.argv[1]=='sdk':
        print(sdk())
    elif sys.argv[1]=='bench':
        import resource
        subprocess.run(sys.argv[2:],check=True)
        rss=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        print('maximum resident bytes',rss if sys.platform=='darwin' else rss*1024)
    elif sys.argv[1]=='pin':
        print(compiler())
    elif sys.argv[1]=='hash':
        exe=Path(shutil.which(os.environ['LASER']) or os.environ['LASER'])
        print(hashlib.sha256(exe.read_bytes()).hexdigest())
