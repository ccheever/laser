#!/usr/bin/env python3
"""Install an experiment-local SDK without modifying HOME or shell configuration.

The download endpoint is upstream's mutable 'latest'. We retain downloaded archives
and record hashes/versions; measured results are tied to that receipt, not to latest.
Use --refresh explicitly to replace the local toolchain with a newer upstream build.
"""
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parent
TOOLS = ROOT / '.tools'
DEST = TOOLS / 'node_modules/moonbit-sdk'
LINK = TOOLS / 'moonbit'


def main():
    if LINK.exists() and '--refresh' not in sys.argv:
        print('Using existing experiment-local MoonBit SDK; --refresh opts into an update.')
        return
    target = {('Darwin', 'arm64'): 'darwin-aarch64',
              ('Linux', 'x86_64'): 'linux-x86_64',
              ('Linux', 'aarch64'): 'linux-aarch64'}.get((platform.system(), platform.machine()))
    if target is None:
        raise SystemExit('Unsupported SDK platform; see the MoonBit download documentation.')
    TOOLS.mkdir(exist_ok=True)
    cache = TOOLS / 'cache'
    cache.mkdir(exist_ok=True)
    urls = {
        'sdk': f'https://cli.moonbitlang.com/binaries/latest/moonbit-{target}.tar.gz',
        'core': 'https://cli.moonbitlang.com/cores/core-latest.tar.gz',
    }
    archives = {}
    for name, url in urls.items():
        archive = cache / f'{name}.tar.gz'
        if '--refresh' in sys.argv or not archive.exists():
            print('Downloading', url, flush=True)
            urllib.request.urlretrieve(url, archive)
        archives[name] = {'url': url, 'sha256': hashlib.sha256(archive.read_bytes()).hexdigest()}
    # Stage outside the live SDK so a failed extraction never replaces a usable install.
    staged = Path(tempfile.mkdtemp(prefix='sdk-', dir=TOOLS))
    try:
        for name, subdir in (('sdk', ''), ('core', 'lib')):
            directory = staged / subdir
            directory.mkdir(exist_ok=True)
            with tarfile.open(cache / f'{name}.tar.gz') as archive:
                # Python 3.9 ships on the test Mac; validate paths explicitly
                # rather than relying on the newer tarfile extraction filter.
                base = directory.resolve()
                for member in archive.getmembers():
                    destination = (base / member.name).resolve()
                    destination.relative_to(base)
                    if member.issym():
                        (destination.parent / member.linkname).resolve().relative_to(base)
                    elif not (member.isfile() or member.isdir()):
                        raise ValueError('Unsupported archive member: ' + member.name)
                archive.extractall(directory)
        for binary in (staged / 'bin').iterdir():
            if binary.is_file():
                binary.chmod(binary.stat().st_mode | 0o111)
        tcc = staged / 'bin/internal/tcc'
        if tcc.exists():
            tcc.chmod(tcc.stat().st_mode | 0o111)
        DEST.parent.mkdir(exist_ok=True)
        if DEST.exists():
            shutil.rmtree(DEST)
        staged.rename(DEST)
        if LINK.is_symlink():
            LINK.unlink()
        LINK.symlink_to('node_modules/moonbit-sdk', target_is_directory=True)
    finally:
        if staged.exists():
            shutil.rmtree(staged)
    env = {**os.environ, 'MOON_HOME': str(LINK), 'PATH': str(LINK / 'bin') + os.pathsep + os.environ['PATH']}
    version = subprocess.check_output([str(LINK / 'bin/moon'), 'version', '--all'], env=env, text=True)
    subprocess.run([str(LINK / 'bin/moon'), '-C', str(LINK / 'lib/core'), 'bundle', '--warn-list', '-a', '--all'], env=env, check=True)
    receipt = {'platform': target, 'archives': archives, 'version': version,
               'warning': 'latest is mutable; preserve cache archives to reproduce this toolchain.'}
    (TOOLS / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(version)


if __name__ == '__main__':
    main()
