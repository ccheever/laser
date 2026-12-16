"""Recheck the non-equivalent survivors on the current sources and vectors."""
from pathlib import Path
from cases import cases
from join import join
from mutate import run_replay

def recheck():
    exclusions = {tuple(row.split('\t')[:2]) for row in
                  Path('mutation-survivors.tsv').read_text().splitlines()[1:]}
    text = join() + cases()
    results = {}
    seen = set()
    for sweep in sorted(Path('oracle/sweeps').glob('*.tsv')):
        rows = [row.split('\t') for row in sweep.read_text().splitlines()[1:]]
        summary = dict(sampled=len(rows),initially_refused=0,rechecked=0,equivalent=0)
        results[sweep.stem] = summary
        for path,line,kind,old,new,result,seconds,source in rows:
            if result=='refused':
                summary['initially_refused']+=1
                continue
            assert result=='SURVIVED'
            key=(sweep.stem,line)
            if key in exclusions:
                seen.add(key)
                summary['equivalent']+=1
                continue
            assert source in Path(path).read_text() and text.count(source)==1,source
            changed=source.replace(old,new,1)
            assert source!=changed
            status=run_replay(text.replace(source,changed))
            print(sweep.stem,line,old,new,status,flush=True)
            assert status in (1,2), (sweep.stem,line,changed)
            summary['rechecked']+=1
    assert seen==exclusions
    return results

if __name__=='__main__':
    print(recheck())
