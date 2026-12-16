"""Run changed subjects in scratch. A regular audit only reads the ledgers."""
import csv
import hashlib
import json
from pathlib import Path
import shutil
import subprocess as sp


def sweep(work, source, program, fast, pin, refresh):
    body = Path(source + '.lsrk').read_text()
    files = {source + '.lsrk': body.encode()}
    for label, joined in [('fast', fast), ('full', program)]:
        prefix, suffix = joined.split(body)
        files[label+'.head'] = prefix.encode()
        files[label+'.tail'] = suffix.encode()
    for f in Path('vendor/base').glob('*.lsrk'):
        files[f.name] = f.read_bytes()

    def command(label):
        return ('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '
                f'cat {label}.head {source}.lsrk {label}.tail > subject.lsrk && '
                '"$LASER" test subject.lsrk --json --pilot-fuel 300000000')

    args = ['kmutate', source+'.lsrk', '--root', '.', '--jobs', '2', '--max', '40',
            '--fast', command('fast'), '--run', command('full')]
    hashes = {k: hashlib.sha256(v).hexdigest() for k,v in sorted(files.items())}
    hashes['sweep.py'] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    identity = dict(pin=pin, inputs=hashes, command=args)
    marker = '# '+json.dumps(identity, sort_keys=True, separators=(',',':'))+'\n'
    ledger = Path('oracle')/(source+'.tsv')
    if not ledger.exists() or not ledger.read_text().startswith(marker):
        ledger = work/ledger.name
        if not ledger.exists() or not ledger.read_text().startswith(marker):
            if not refresh:
                raise ValueError(f'changed {source} sweep inputs, run check.sh sweep and review its output')
            dest = work/('sweep_'+source)
            if dest.exists():
                shutil.rmtree(dest)
            dest.mkdir()
            for name, data in files.items():
                (dest/name).write_bytes(data)
            output = work/(source+'.raw.tsv')
            output.unlink(missing_ok=True)
            proc = sp.run(args+['--out',str(output)], cwd=dest)
            if proc.returncode and (proc.returncode!=1 or not output.exists() or 'SURVIVED' not in output.read_text()):
                proc.check_returncode()
            ledger.write_text(marker+output.read_text())
    records = list(csv.DictReader(ledger.read_text().splitlines()[1:], delimiter='\t'))
    assert records and len(records)<=40 and all(
        r['file']==source+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in records)
    return records, hashlib.sha256(ledger.read_bytes()).hexdigest()
