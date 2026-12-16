"""Build and verify the Markdown provider independently of the crate replay."""
from pathlib import Path
import csv,hashlib,json,os,shutil,subprocess,sys
from shared_gate import build,replay,LASER,run
from shared_guards import guards

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def pin(env,filename,tree):
    for name in env:
        if os.environ.get(name):return os.environ[name]
    if os.environ.get('KPORT'):
        p=Path(os.environ['KPORT'])/filename
        if p.is_file():return p.read_text().strip()
    return run('git','-C',tree,'rev-parse','HEAD').strip()

def inputs(d):
    names=['shared/markdown.lsrk','shared/markdown_bridge.h','shared/publish.py',
           'oracle/source.py','oracle/shared_client.c','oracle/shared_gate.py',
           'oracle/shared-vectors.json','oracle/shared_import.lsrk','oracle/parity.py',
           'oracle/shared_wasm.js','oracle/shared-mutations.tsv','oracle/shared_guards.lsrk',
           'oracle/shared_guards.py','oracle/check_shared.py']
    hashes={name:sha(name) for name in names}
    hashes.update({str(p):sha(p) for p in Path('vendor').rglob('*') if p.is_file()})
    hashes['markdown_core.lsrk']=sha(d/'markdown_core.lsrk')
    return hashes

def verify(d,compiler):
    manifest=json.loads(Path('oracle/shared-sweep.json').read_text())
    hashes=inputs(d)
    if manifest['compiler']!=compiler or manifest['inputs']!=hashes:
        raise SystemExit('shared sweep inputs or compiler changed')
    with open('oracle/shared-mutations.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    if not rows or len(rows)!=manifest['seeded']:raise ValueError('incomplete samples')
    lines=Path('shared/markdown.lsrk').read_text().splitlines()
    for row in rows:
        if not lines[int(row['line'])-1][int(row['column'])-1:].startswith(row['was']):
            raise ValueError(row)
        if row['result']!='refused' and not row['resolution'].isdigit():raise ValueError(row)
    print('matched',len(hashes),'provider sweep hashes and',len(rows),'samples',flush=True)
    return sha('oracle/shared-sweep.json')

def main():
    d=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'markdown-shared'
    d.mkdir(parents=True,exist_ok=True)
    if sys.argv[1]=='build':
        print(build(d).strip())
        return
    evidence=d/'evidence.json'
    evidence.unlink(missing_ok=True)
    binary=Path(shutil.which(LASER)).resolve()
    compiler=pin(['K_PIN','LASER_PIN','COMPILER_PIN'],'compiler-pin',binary.parent)
    exact3=pin(['EXACT3_PIN'],'exact3-pin',os.environ['RUST_TREE'])
    before=sha(binary)
    result=replay(d,'check')
    run('clang','-std=c11','-O1','-DMD_CHECK_MAIN','-fsanitize=address,undefined',
        '-fno-sanitize-recover=all','-ffp-contract=off','oracle/shared_client.c','-I',d,
        d/'markdown_core.c',d/'markdown.c','-o',d/'sanitized')
    run(d/'sanitized')
    print('matched native ownership, simultaneous results and release under ASan/UBSan',flush=True)
    status=guards(d)
    if status:raise ValueError('private publication guard', status)
    print('matched invalid field, empty output, reversed bounds and cross-page publication checks',flush=True)
    sweep=verify(d,compiler)
    if sha(binary)!=before:raise ValueError('compiler changed')
    result.update(compiler=compiler,compiler_sha256=before,exact3=exact3,
                  sweep_sha256=sweep,asan_ubsan=True,complete=True)
    evidence.write_text(json.dumps(result,indent=2)+'\n')

if __name__=='__main__':main()
