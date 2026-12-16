"""Negative controls for the two Core adapters whose answers are process outcomes."""
from pathlib import Path
import hashlib,json,os,shutil,subprocess

root=Path.cwd()
env=os.environ.copy()
target=Path(env['CARGO_TARGET_DIR']).resolve()
work=target/'probe-core-products'
rust=Path(env.get('RUST_TREE',root.parents[4]/'rust')).resolve()
src=rust/'engine/core-products'
env.update(TMPDIR=str(work), CARGO_PROFILE_DEV_DEBUG='0', CARGO_PROFILE_RELEASE_LTO='false')
cmd=['cargo','test','--offline','--locked','-p','exact-core-products','--test','selection','--no-run','--message-format=json']
records=subprocess.run(cmd,cwd=rust,env=env,check=True,capture_output=True,text=True)
for rec in map(json.loads,records.stdout.splitlines()):
    if 'core-products' not in rec.get('package_id',''):continue
    if rec.get('target',{}).get('name')=='build-script-build':
        stock=Path(rec['filenames'][0])
    if rec['reason']=='build-script-executed':
        products=Path(rec['out_dir'])

def fingerprint(path):
    return {p.name:hashlib.sha256(p.read_bytes()).hexdigest()
            for p in path.iterdir() if p.suffix in ('.plan','.rs')}

expected=(0,(products.parent/'run/stdout').read_bytes(),fingerprint(products))

def build(exe,name):
    path=work/name
    if path.exists():shutil.rmtree(path)
    path.mkdir()
    run=subprocess.run([exe],cwd=src,env=dict(env,OUT_DIR=str(path)),capture_output=True)
    return run.returncode,run.stdout,fingerprint(path)

def example(folder):
    return subprocess.run([work/folder/'suite'],cwd=work,env=env,capture_output=True).returncode

# For a command adapter, substituting after it returns must replace its
# entire answer, including any file outputs. Use separate publication
# directories so a failed K attempt cannot contaminate the stock answer.
def probe(entry):
    env['R9']=entry
    if entry in ('cp_job','cp_fixture','cp_find','cp_bindings'):
        actual=build(work/'products_build','negative-k')
        substituted=build(stock,'negative-rust')
        reference=expected
    else:
        actual=example('examples_k')
        substituted=example('examples_reference')
        reference=0
    def require_response(answer):
        if answer==reference:
            raise ValueError('unresponsive to changed K result: '+entry)
    require_response(actual)
    if substituted!=reference:raise RuntimeError('stock control failed: '+entry)
    try:require_response(substituted)
    except ValueError:return entry
    raise AssertionError('Rust substitution accepted: '+entry)

path=root/'evidence.json'
data=json.loads(path.read_text())
ctrl=data['controls']
assert data['passed'] and data['compiler']==env['K_PIN']
data['passed']=False
path.write_text(json.dumps(data,indent=2)+'\n')
# Exercise the exact first-match predicate from the original build script
# over random UTF-8 intern tables, including duplicate and empty rows.
predicate=(src/'build.rs').read_text().split('.position(',1)[1].split(')',1)[0]
assert '0.875em' in predicate
columns=(root/'oracle/columns.rs').read_text().replace('ORIGINAL_PREDICATE',predicate)
(work/'columns.rs').write_text(columns)
env['BINDINGS']=str(work/'abi/port.rs')
compile_cmd=['rustc','--edition=2021','-O','columns.rs','-L','native=.','-lstatic=port','-o','columns']
subprocess.run(compile_cmd,cwd=work,env=env,check=True)
columns=subprocess.check_output([work/'columns'],cwd=work,env=env,text=True).strip()
assert columns.startswith('matched ') and int(columns.split()[1])>=1_000_000
data['additional']=[r for r in data['additional'] if 'interned' not in r]+[columns]
data['rungs']['2'].append(dict(command=' '.join(compile_cmd)+' && ./columns',exit=0,results=[columns]))
print(columns,flush=True)
for name in ctrl['entries']:
    if name in ctrl['rust_substitutions']:continue
    ctrl['rust_substitutions'].append(probe(name))
    print('refused stock substitution',name,flush=True)
assert sorted(ctrl['rust_substitutions'])==ctrl['entries']
data['rungs']['3'].append(dict(command='python3 oracle/substitute.py',exit=0,
        original=' '.join(cmd),refused=len(ctrl['rust_substitutions'])))
data['passed']=True
path.write_text(json.dumps(data,indent=2)+'\n')
