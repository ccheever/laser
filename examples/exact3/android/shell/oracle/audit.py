"""Keep previous samples distinct from faults injected on the current run."""
import csv, subprocess, json, hashlib, re, os
from pathlib import Path

def sampled(modules, work, run, refresh, program, selected):
    fields = ['file','line','class','was','became','result','seconds','source']
    table = Path('oracle/mutations.tsv')
    def read(path):
        with path.open() as stream:
            return list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))

    prior=json.loads(Path('oracle/prior-sweep.json').read_text())
    def digest(text):
        return hashlib.sha256(text.encode()).hexdigest()
    lines=table.read_text().splitlines(keepends=True)
    original=lines[0]+''.join(l for l in lines[1:] if l.split('.')[0] in prior['files'])
    assert digest(original)==prior['ledger'], 'prior ledger changed'
    saved=read(table)
    rows=[]
    rerun=[]
    pins={}
    counts = {}
    for name in modules:
        if name.startswith('vendor/'):
            continue
        path = Path(name+'.lsrk')
        sample = sum(r['file']==path.name for r in saved)
        assert 0<sample<=40, name
        if name in prior['files']:
            bodies=re.findall(r'(?m)^(?:@export_abi\n)?(?:pub )?fn \w+\(.*\n(?:\t.*\n|\n)*',selected(program,name))
            fingerprints={'source':digest(path.read_text()),'tests':digest('\n'.join(b.rstrip() for b in bodies))}
            assert fingerprints==prior['files'][name], 'renew changed sample: '+name
            pins[name]=prior['compiler']
        if refresh and name not in prior['files']:
            pins[name]=os.environ.get('K_PIN') or os.environ['LASER_PIN']
            rerun.append(name)
            output = work/(name+'.tsv')
            try:
                run('kmutate',path,'--root','.','--max',37 if name=='clock' else 40,'--timeout',120,'--jobs',3,
                    '--run','./check.sh replay '+name,'--out',output)
            except subprocess.CalledProcessError as error:
                # kmutate exits 1 for survivors. Only accept a complete
                # ledger with an explained survivor and no timeouts.
                if error.returncode!=1 or not output.exists() or not any(
                        r['result']=='SURVIVED' for r in read(output)):
                    raise
            rows.extend(read(output))
        else:
            rows.extend(r for r in saved if r['file']==path.name)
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
    assert len(rows)==len(saved)
    if refresh:
        with (work/table.name).open('w') as stream:
            # kmutate emits raw K source, including byte-string quotes.
            writer = csv.DictWriter(stream,fields,delimiter='\t',lineterminator='\n',
                                    quoting=csv.QUOTE_NONE,quotechar=None)
            writer.writeheader()
            writer.writerows(rows)
        assert read(work/table.name)==rows
    return dict(sampled=len(rows),refused=sum(counts.values()),refused_by_module=counts,
                equivalent=len(rows)-sum(counts.values()),source=str(table),rerun=rerun,compiler_by_module=pins,regenerate='./check.sh audit')
