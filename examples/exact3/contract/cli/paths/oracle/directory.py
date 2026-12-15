"""Reproduce the filesystem port's join and stage its Linux host adapter."""
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
vendor = here.parents[1]/'vendor/filesystem'


def join():
    modules = (here/'filesystem.order').read_text().splitlines()
    chunks = [(vendor/(name+'.lsrk')).read_bytes() for name in modules]
    Path('fs.lsrk').write_bytes(b''.join(c+b'\n' for c in chunks))


def stage(dest, abi):
    folder=dest/'cli_fs'
    folder.mkdir(exist_ok=True)
    for name in ('host.rs','mod.rs'):
        shutil.copyfile(here/'adapter/directory'/name,folder/name)
    shutil.copyfile(abi/'fs.rs',folder/'fs.rs')


if __name__=='__main__':
    if sys.argv[1:] == ['join']:
        join()
    elif sys.argv[1:] == ['stage']:
        stage(Path.cwd(),Path('abi'))
    else:
        raise SystemExit('directory.py join | stage')
