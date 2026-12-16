"""Compare projected inputs with the corresponding pinned Rust statements."""
from pathlib import Path
import re


def run(c, count=1_000_000):
    gate=(c.tree/'loop/src/gate.rs').read_text()
    units=(c.tree/'loop/src/units.rs').read_text()
    code=Path('oracle/ledger.rs').read_text()
    for name,source,start,end in [
        ('REPORTED',gate,'let reported: HashSet<_>', 'verdict.not_started.extend(unreported);'),
        ('REMOVE',gate,'records.sort_unstable();','fs::remove_file(path)?;'),
        ('CHARGE',gate,'*charged += output.elapsed_ms','Ok(output)'),
        ('HARD',units,'pub(crate) fn hard_over(', 'pub(crate) fn reads_unit_file('),
    ]:
        assert source.count(start)==1,start
        pos=source.index(start)
        code=code.replace('/*'+name+'*/',source[pos:source.index(end,pos)])
    (c.work/'ledger.rs').write_text(code)
    result={}
    for checked,debug in [('yes','no'),('no','yes')]:
        c.run(['rustc','--edition=2021','ledger.rs','-O','-C','overflow-checks='+checked,
               '-C','debug-assertions='+debug,'-L','.','-l','static=gate','-o','ledger'])
        if checked=='no':
            observed=c.run(['./ledger','20','record'])
            vectors=Path('oracle/ledger-vectors.txt')
            if not vectors.exists() and count<1_000_000:
                vectors.write_text(observed)
            assert vectors.read_text()==observed
        log=c.run(['./ledger',str(count)]).strip()
        print(log,flush=True)
        if checked=='yes':
            m=re.fullmatch(r'debit (\d+) checked (\d+)',log)
            assert m and int(m[1])==count and int(m[2])>0
            result.update(checked=count,checked_panics=int(m[2]))
        else:
            assert log==f'debit {count} wrapping 0 unreported {count} remove {count}'
            result.update(wrapping=count,unreported=count,remove=count)
    return result
