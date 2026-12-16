"""Keep the two replay programs independent so new vectors need only their own sweep."""
import csv, hashlib, json, os, shutil
from pathlib import Path
import run

def inputs(part):
    cases = run.tests(part)
    body = run.code(part)
    with (run.here/'mutations.tsv').open() as f:
        faults = [(name,a,b) for name,a,b in csv.reader(f,delimiter='\t')
                  if name.startswith('rows_')==(part=='retained')]
    for name,a,b in faults:
        assert body.count(a)==1 and a!=b, (name,a,body.count(a))
    digest = hashlib.sha256()
    for data in [body, cases, json.dumps(faults), os.environ['K_PIN']]:
        digest.update(data.encode())
    for path in [run.root/'oracle'/f for f in ('writers.py','focus.py','test_report.py')]+[
        run.here/'run.py', run.here/'faults.py', *sorted((run.root/'vendor').rglob('*.lsrk'))]:
        digest.update(path.read_bytes())
    digest.update(Path(shutil.which(os.environ['LASER'])).read_bytes())
    return body,cases,faults,digest.hexdigest()

def validate(c):
    records = {}
    for part in ('base','retained'):
        body,cases,faults,digest = inputs(part)
        path=run.here/(part+'-faults.json')
        saved=json.loads(path.read_text()) if path.exists() else {}
        names=[name for name,_,_ in faults]
        if saved.get("sha256")!=digest or os.environ.get("KS_FORCE_FAULTS")=="1":
            folder=c.work/('tree-'+part)/'tree'/'oracle'
            folder.mkdir(parents=True,exist_ok=True)
            with (folder/'mutations.tsv').open('w') as f:
                csv.writer(f,delimiter='\t').writerows(faults)
            start=len(c.stage.get('commands',[]))
            saved=c.writers.mutation_pass(folder,body,cases,c.run,c.laser,c.arms,folder)
            saved.update(sha256=digest, compiler_pin=os.environ['K_PIN'], commands=c.stage['commands'][start:])
        assert saved['tests']>0 and saved['arms']==c.arms and saved['refused']==names
        assert saved['compiler_pin']==os.environ['K_PIN']
        records[part]=saved
    return records
