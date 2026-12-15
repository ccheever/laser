"""Normalize the kmutate samples. Only a recorded refusal counts."""
import csv
from pathlib import Path

def consolidate(folders):
    with Path('oracle/kmutate.tsv').open('w') as fp:
        keys=['file','line','class','was','became','result','seconds','source']
        writer=csv.DictWriter(fp,keys,delimiter='\t',lineterminator='\n')
        writer.writeheader()
        for path in sorted(Path().glob('*.lsrk')):
            reports=[Path(d)/(path.name+'.tsv') for d in folders]
            report=next(r for r in reports if r.is_file())
            cases=list(csv.DictReader(report.open(),delimiter='\t'))
            assert cases,path
            for case in cases:
                assert case['result']=='refused',case
                writer.writerow(case)

if __name__=='__main__':
    import sys
    consolidate(sys.argv[1:])
