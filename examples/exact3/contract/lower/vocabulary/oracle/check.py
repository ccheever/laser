"""Harvest answers from the pinned crate and test the same inputs on all arms."""
import hashlib
import json
import os
import platform
import re
import subprocess as sp
import sys
from pathlib import Path

env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve()/'lower_vocabulary'
work.mkdir(exist_ok=True, parents=True)
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = Path('oracle/vectors.tsv')
source = '\n'.join(Path(x).read_text() for x in Path('sources.txt').read_text().splitlines())
lib = work/'library.lsrk'
lib.write_text(source)

def run(*args, **kwargs):
    p = sp.run(args, stdout=sp.PIPE, stderr=sp.STDOUT, text=True, **kwargs)
    if p.returncode:
        sys.exit(p.stdout[-4000:] or str(args))
    return p.stdout

def harvest():
    tree = Path(env['RUST_TREE']).resolve()
    if mode=='isolated':
        text=(tree/'contract/lower/src/dataset.rs').read_text()
        body=text[text.index('pub fn is_word'):text.index('\n}',text.index('pub fn is_word'))+2]
        h=Path('oracle/harvest.rs').read_text().replace('use contract_lower::dataset;', 'mod dataset {\n'+body+'\n}')
        (work/'isolated.rs').write_text(h)
        run('rustc','--edition=2021','-O',work/'isolated.rs','-o',work/'harvest')
        return run(work/'harvest')
    raw = sp.check_output(['cargo','build','--offline','--locked','--release',
                           '-p','contract-lower','--message-format=json'], cwd=tree)
    libs = {}
    for line in raw.splitlines():
        item = json.loads(line)
        if item['reason']=='compiler-artifact':
            for filename in item['filenames']:
                if filename.endswith('.rlib'):
                    libs[item['target']['name']] = Path(filename)
    args = ['rustc','--edition=2021','-O','-C','panic=abort']
    for folder in sorted({p.parent for p in libs.values()}):
        args.extend(['-L',f'dependency={folder}'])
    for name in ['contract_lower']:
        args.extend(['--extern',f'{name}={libs[name]}'])
    run(*args,'oracle/harvest.rs','-o',work/'harvest')
    return run(work/'harvest')

def literal(s):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92)
                          else f'\\x{c:02x}' for c in s.encode()) + '"'

def cases():
    for line in vectors.read_text().splitlines():
        kind, word, result = line.split('\t')
        assert kind=='word'
        yield f'cl_dataset_is_word({literal(word)})=={result}'

if mode not in ['k','replay']:
    fresh = harvest()
    if mode in ('record','isolated'):
        vectors.write_text(fresh)
    if fresh != vectors.read_text():
        sys.exit('Rust answers drifted')
checks=list(cases())
tests = '\n'.join(f'pub fn test_cl_vocabulary_{i}() -> bool:\n  facets no_gc, fuel\n  return {c}\n'
                  for i,c in enumerate(checks))
test = work/'parity.lsrk'
test.write_text(source+'\n'+tests)
if mode!='replay':
    proof = run(laser,'verify',lib,'--lean')
    print(proof[-220:])
    approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',proof).groups())
    run(laser,'build',lib,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'libvocabulary.a')

replay = run(laser,'test',test)
print(replay[-230:])
assert f'{len(checks)}/{len(checks)} passed' in replay
if mode in ['replay','k']:
    sys.exit(0)
suite = work/'suite.lsrk'
suite.write_text(source+'\n'+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
exports = [arg for i in range(len(checks)) for arg in ('--wasm-export',f'laser_test_cl_vocabulary_{i}')]
run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*exports,cwd=work)
print(run('node',Path('oracle/wasm.js').resolve(),str(len(checks)),cwd=work))
mutant=work/'mutated.lsrk'
mutant.write_text(test.read_text().replace('c>=97','c>97',1))
bad=sp.run([laser,'test',mutant],stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
assert bad.returncode and 'FAIL test_cl_vocabulary_' in bad.stdout, bad.stdout[-600:]
report = dict(oracle=mode,compiler=env['K_PIN'], rust=env['EXACT3_PIN'], rustc=run('rustc','--version').strip(),
              host=platform.platform(),source_sha256=hashlib.sha256(lib.read_bytes()).hexdigest(),
              vectors_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
              rung1=dict(commands=['laser verify --lean','laser build --release --lean native and wasm32'],
                         approved=approved,residual=total-approved),
              rung2=dict(commands=['cargo build --release --offline --locked -p contract-lower',
                                   'rustc -O oracle/harvest.rs','laser test parity.lsrk','laser test mutated.lsrk'],
                         passed=len(checks),wasm=len(checks),mutants_refused=1),rung3=None)
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
