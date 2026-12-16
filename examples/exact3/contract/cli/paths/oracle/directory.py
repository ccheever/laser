"""Reproduce the filesystem port's join and stage its Linux host adapter."""
from pathlib import Path
import shutil
import sys
import subprocess
import tempfile

here = Path(__file__).resolve().parent
vendor = here.parents[1]/'vendor/filesystem'


def join():
    modules = (here/'filesystem.order').read_text().splitlines()
    # Run the published join unchanged. Stage only its published base
    # subset so the transitive closure has the identical symbol set.
    with tempfile.TemporaryDirectory(dir=Path.cwd()) as temp:
        wd = Path(temp)
        base = wd/'vendor/base'
        base.mkdir(parents=True)
        for name in ('codec','digest','fields','json','number','pull','radix','text'):
            path = name+'.lsrk'
            (base/path).symlink_to(vendor.parent/'base'/path)
        for name in modules:
            path = name+'.lsrk'
            (wd/path).parent.mkdir(parents=True,exist_ok=True)
            (wd/path).symlink_to(vendor/path)
        (wd/'order').symlink_to(here/'filesystem.order')
        data = subprocess.check_output([sys.executable, here/'filesystem_join.py'], cwd=wd)
        Path('fs.lsrk').write_bytes(data)


def stage(dest, abi):
    folder=dest/'cli_fs'
    folder.mkdir(exist_ok=True)
    for name in ('host.rs','mod.rs','walk.rs'):
        shutil.copyfile(here/'adapter/directory'/name,folder/name)
    shutil.copyfile(abi/'fs.rs',folder/'fs.rs')


if __name__=='__main__':
    if sys.argv[1:] == ['join']:
        join()
    elif sys.argv[1:] == ['stage']:
        stage(Path.cwd(),Path('abi'))
    else:
        raise SystemExit('directory.py join | stage')
