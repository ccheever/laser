"""Keep previous samples distinct from faults injected on the current run."""
import csv, subprocess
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
        sample = {'clock':37}.get(name,40)
        if refresh:
            output = work/(name+'.tsv')
            try:
                run('kmutate',path,'--root','.','--max',sample,'--timeout',120,'--jobs',3,
                    '--run','./check.sh replay '+name,'--out',output)
            except subprocess.CalledProcessError as error:
                # kmutate exits 1 for survivors. Only accept a complete
                # ledger with an explained survivor and no timeouts.
                if error.returncode!=1 or not output.exists() or not any(
                        r['result']=='SURVIVED' for r in read(output)):
                    raise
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
        # Compare actual seeded edits and outcomes, excluding wall time.
        def stable(batch):
            return sorted(tuple(r[f] for f in fields if f!='seconds') for r in batch)
        assert stable(rows)==stable(read(table)), 'sampled mutations or results changed'
    assert len(rows)==sum(37 if name=='clock' else 40 for name in counts)
    if refresh:
        with (work/table.name).open('w') as stream:
            # kmutate emits raw K source, including byte-string quotes.
            writer = csv.DictWriter(stream,fields,delimiter='\t',lineterminator='\n',
                                    quoting=csv.QUOTE_NONE,quotechar=None)
            writer.writeheader()
            writer.writerows(rows)
        assert read(work/table.name)==rows
    return dict(sampled=len(rows),refused=sum(counts.values()),refused_by_module=counts,
                equivalent=len(rows)-sum(counts.values()),source=str(table),rerun=refresh,regenerate='./check.sh audit')
