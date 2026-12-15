"""Keep previous samples distinct from faults injected on the current run."""
import csv
from pathlib import Path

def sampled(modules, work, run, refresh):
    fields = ['file','line','class','was','became','result','seconds','source']
    table = Path('oracle/mutations.tsv')
    def read(path):
        with path.open() as stream:
            return list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))

    rows = [] if refresh else read(table)
    counts = {}
    for name in modules:
        if name.startswith('vendor/'):
            continue
        path = Path(name+'.lsrk')
        sample = {'events':40, 'publication':40, 'windows':40, 'boundary':40, 'lifecycle':40, 'clock':20, 'view':40, 'input':16, 'post':40}.get(name,12)
        if refresh:
            output = work/(name+'.tsv')
            run('kmutate',path,'--root','.','--max',sample,'--run','./check.sh replay '+name,'--out',output)
            rows.extend(read(output))
        subset = [r for r in rows if r['file']==path.name]
        assert len(subset)==sample, name
        lines = path.read_text().splitlines()
        for row in subset:
            assert row['source']==lines[int(row['line'])-1].strip(),row
            if row['result']=='refused':
                continue
            assert row['result']=='SURVIVED' and any(
                all(row[key]==s[key] for key in ['file','line','was','became'])
                for s in read(Path('mutation-survivors.tsv'))), row
        counts[name] = sum(r['result']=='refused' for r in subset)
    if refresh:
        with table.open('w') as stream:
            writer = csv.DictWriter(stream,fields,delimiter='\t',lineterminator='\n',quoting=csv.QUOTE_NONE)
            writer.writeheader()
            writer.writerows(rows)
    return dict(sampled=len(rows),refused=sum(counts.values()),refused_by_module=counts,
                equivalent=len(rows)-sum(counts.values()),source=str(table),regenerate='./check.sh audit')
