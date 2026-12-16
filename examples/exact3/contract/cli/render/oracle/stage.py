"""Compose a private copy of the shared driver with render's additional inputs."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

from inputs import cli, work, snapshot

here = Path(__file__).resolve().parent
stage = work/'driver'
oracle = stage/'oracle'


def replace(path, old, new):
    text = path.read_text()
    if text.count(old)!=1:
        raise RuntimeError(f'Shared driver changed at {path.name}: {old!r}')
    path.write_text(text.replace(old,new))


def prepare():
    base = snapshot()
    print('vendor/base',base['files'],'files match snapshot',base['snapshot'],flush=True)
    stage.mkdir(parents=True,exist_ok=True)
    for item in cli.iterdir():
        if item.name=='oracle':
            continue
        dest = stage/item.name
        if dest.is_symlink():
            dest.unlink()
        dest.symlink_to(item)
    shutil.copytree(cli/'oracle',oracle,dirs_exist_ok=True)
    for name in ('vectors.tsv','mutations.tsv'):
        with (oracle/name).open('ab') as stream:
            stream.write((here/name).read_bytes())
    # Append after all original calls to preserve every original case number.
    marker = '\n}\n\nfn key_bytes('
    replace(oracle/'harvest.rs',marker,'\n'+(here/'quotes.rs').read_text()+marker)
    adapter = oracle/'adapter'
    for module in ('diff','excerpt'):
        path = adapter/(module+'.rs')
        shutil.copyfile(here/'adapter'/path.name,path)
        source = path.read_text().replace('#[cfg(test)]\nfn quoted','pub fn quoted')
        source = source.replace('FORCE_PAGES: bool = false','FORCE_PAGES: bool = true')
        source = source.replace('WINDOW: usize = 1 << 20','WINDOW: usize = 32')
        if 'WINDOW: usize = 32' not in source:
            raise RuntimeError('missing forced page width')
        (work/('paged_'+path.name)).write_text(source)
    replace(adapter/'integrate.py',"('excerpt', 'cap', 'diff')","('excerpt', 'cap', 'diff', 'wide')")
    with (adapter/'link.rs').open('a') as stream:
        stream.write('#[path = "abi/wide.rs"] mod wide;\n'
                     'pub use wide::{cli_wide_quote,cli_wide_cap,cli_wide_diff};\n')
    sweep = oracle/'sweep.rs'
    with sweep.open('a') as stream:
        stream.write((here/'large.rs').read_text())
    replace(sweep,'    generated();','    large_cases();\n    generated();')
    replace(sweep,'extern crate self as cli_k;', '''extern crate self as cli_k;
#[path="abi/wide.rs"] mod wide;
use wide::{cli_wide_quote,cli_wide_cap,cli_wide_diff};
mod paged_diff;
mod paged_excerpt;''')
    replace(sweep,'        let mut bytes = a.into_bytes();', '''        let source = a.clone();
        let overlay_error = e.clone();
        let mut bytes = a.into_bytes();''')
    replace(sweep,'        let got = excerpt_adapter::cap_diagnostics(rows);',
            '        let paged_rows = rows.clone();\n        let got = excerpt_adapter::cap_diagnostics(rows);')
    replace(sweep,'        total += 1;', (here/'compare.rs').read_text()+'        total += 1;')
    driver = oracle/'check.py'
    replace(driver,"for module in ('excerpt', 'cap', 'diff'):",
            "for module in ('excerpt', 'cap', 'diff', 'wide'):")
    replace(driver,"'-l', 'static=cap')","'-l', 'static=cap', '-l', 'static=wide')")
    replace(driver,'    audit()\n',"""    sys.path.insert(0,str(repo/'render/oracle'))
    from review import audit_render
    audit_render(work,oracle,run,evidence,failures)
""")


if __name__=='__main__':
    prepare()
    sys.exit(subprocess.call([sys.executable,'-u','oracle/check.py','--group'],cwd=stage))
