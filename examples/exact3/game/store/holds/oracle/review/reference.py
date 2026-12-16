"""Supplemental G3 comparison with the original private Rust owner."""
import json
from pathlib import Path


def compare(rust,work,driver):
    driver.phase='lending'
    here=Path('holds/oracle/review')
    stock=rust/'game/store/src/holds.rs'
    (work/'holds.rs').write_bytes(stock.read_bytes())
    (work/'main.rs').write_bytes((here/'lending.rs').read_bytes())
    src=driver.join(['types.lsrk','holds/stack.lsrk','holds/owner.lsrk'])
    unit=work/'holds.lsrk'
    unit.write_text(src)
    driver.run(driver.laser,'build',unit,'--owner','GsHolds','--release','--lean',
               '--emit-abi',work/'loans','--static-lib',work/'libholds.a')
    driver.run('env','STORE_OWNER='+str(work/'loans/holds.rs'),'rustc','--edition=2021',
               '-C','debug-assertions=yes','main.rs','-L','.', '-l','static=holds',
               '-o','compare',cwd=work)
    rows=driver.run(work/'compare').splitlines()
    assert len(rows)==len(set(rows))==8
    result=dict(driver.report,command='./check.sh lending',rustc=driver.run('rustc','--version').strip(),
                source_sha256=driver.digest(src),rust_sha256=driver.digest(stock.read_text()),
                cases=rows,commands=driver.steps)
    (here/'lending.json').write_text(json.dumps(result,indent=2)+'\n')
    print(len(rows),'stock and K outcomes matched')
