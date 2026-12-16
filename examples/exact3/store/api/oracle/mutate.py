import json, os, pathlib, subprocess, sys
from pathlib import Path
from test_report import complete
id, directory = sys.argv[1:]
src = Path(id+'_tests.lsrk').read_text()
mutant = Path(id+'_mutant.lsrk')
results = []
for line in (Path(directory)/'oracle/mutations.tsv').read_text().splitlines():
    name, before, after = line.split('\t')
    before = before.replace(r"\n","\n").replace(r"\t","\t")
    assert src.count(before)==1,(name,src.count(before))
    after = after.replace(r"\n","\n").replace(r"\t","\t")
    mutant.write_text(src.replace(before,after))
    proc = subprocess.run([sys.executable, str(Path(__file__).with_name('limit.py')), '60',
                           os.environ['LASER'],'test',str(mutant),'--target=native64','--json'],capture_output=True,text=True)
    Path(id+'-mutation-'+name+'.log').write_text(proc.stdout+proc.stderr)
    if proc.returncode == 124:
        raise RuntimeError(f"mutant {name} exceeded 60 seconds")
    try:
        result=json.loads(proc.stdout)
    except ValueError:
        raise RuntimeError((name,proc.stdout[:500],proc.stderr[:500]))
    complete(result, str(mutant))
    assert proc.returncode == 1 and not result['ok'] and result['failed']>0,(name,result)
    results.append(name)
    print(id,'refused',name,flush=True)
Path(id+'-mutations.json').write_text(json.dumps(results))
