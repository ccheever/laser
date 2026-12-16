"""Summarize a predeclared alternating-order baseline. Keep every pair."""
from pathlib import Path
from statistics import median
def summarize(text):
    rows=[list(map(int,line.split(','))) for line in text.splitlines()[1:]]
    assert len(rows)==12
    ratios=[k/r for _,r,k,c in rows[1:]]
    noise=[c/r for _,r,k,c in rows[1:]]
    return dict(workload='one 101-byte transaction from a fresh Cursor',
                clock='elapsed ns per 20000 complete reads',warmup_pairs=1,pairs=11,
                paired_ratio_median=median(ratios),range=[min(ratios),max(ratios)],
                rust_control_median=median(noise),rust_control_range=[min(noise),max(noise)],
                memory=text.splitlines()[0],raw='samples.txt')
if __name__=='__main__': print(summarize(Path('samples.txt').read_text()))
