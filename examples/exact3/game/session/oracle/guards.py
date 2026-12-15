"""Private adapter boundaries have no counterpart on the Rust public surface."""
from pathlib import Path
import hashlib, json, os, re, subprocess, tempfile

from sources import joined
source = joined(Path('join').read_text().split())
tests = Path('oracle/guards.lsrk').read_text()
result = {'source_sha256': hashlib.sha256(source.encode()).hexdigest(),
          'command': '$LASER test $WORK/guards.lsrk', 'mutations': {}}
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as folder:
    path = Path(folder) / 'guards.lsrk'
    def run(src):
        path.write_text(src+'\n'+tests)
        return subprocess.run([os.environ['LASER'],'test',path],
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,
                              env={**os.environ,'TMPDIR':folder})

    baseline = run(source)
    print(baseline.stdout,flush=True)
    baseline.check_returncode()
    result['three_arm'] = int(re.search(r'(\d+)/\d+ passed',baseline.stdout)[1])
    for row in Path('oracle/guards.tsv').read_text().splitlines():
        name, original, altered = row.split('\t')
        original, altered = [s.replace(r'\n','\n').replace(r'\t','\t') for s in (original,altered)]
        assert source.count(original)==1, original
        bad = run(source.replace(original,altered))
        witness = re.search('FAIL (test_gs_[a-z_]+)',bad.stdout)
        assert bad.returncode and witness,(name,bad.stdout)
        result['mutations'][name] = witness[1]
(Path(os.environ['SESSION_RESULTS'])/'guards.json').write_text(json.dumps(result,indent=2)+'\n')
print('Rejected',len(result['mutations']),'guard mutations')
