import os
from pathlib import Path
import subprocess
from adapter.run import restore

def install(root):
    target=root/'engine/core-engine/src/carried.rs'
    source=target.read_text()
    assert source.rstrip().endswith('}') and 'mod material_tests {' in source
    end=source.index('\n}',source.index('mod material_tests {'))
    target.write_text(source[:end]+'\n'+Path('oracle/stock_rows.rs').read_text()+source[end:])
    return target,source


def extract(text):
    return [line.split('FIELDS\t',1)[1] for line in text.splitlines() if 'FIELDS\t' in line]


def harvest(rust, scratch):
    root=restore(rust,scratch)
    target,source=install(root)
    flags=(os.getenv('RUSTFLAGS','')+' --cfg exact_native --cfg exact_host_appkit').strip()
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--lib','fields_stock_rows','--','--nocapture']
    log=scratch/'stock_rows.log'
    with log.open('w') as out:
        p=subprocess.run(cmd,cwd=root,env={**os.environ,'RUSTFLAGS':flags},stdout=out,stderr=subprocess.STDOUT)
    target.write_text(source)
    text=log.read_text()
    if p.returncode or '1 passed' not in text:
        raise RuntimeError(text[-3000:])
    rows=extract(text)
    assert rows
    return '\n'.join(rows)+'\n', 'RUSTFLAGS="'+flags+'" '+' '.join(cmd)

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    (work/'stock_rows.tsv').write_text(harvest(Path(os.environ['RUST_TREE']),work)[0])
