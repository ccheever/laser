import json, os, re, subprocess, platform, shutil, sys
from pathlib import Path

here = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']) / 'cli-projection'
work.mkdir(exist_ok=True, parents=True)
laser = os.environ['LASER']
evidence = dict(host=platform.platform(), compiler_pin=os.environ['K_PIN'],
                exact3_pin=os.environ.get('EXACT3_PIN'), rungs={})
if not evidence['exact3_pin']:
    evidence['exact3_pin'] = (Path(os.environ['KPORT'])/'exact3-pin').read_text().strip()

def run(rung, name, *args):
    args = list(map(str, args))
    cmd = ' '.join(args).replace(laser,'$LASER').replace(str(work),'$WORK')
    print(cmd)
    r = subprocess.run(args,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(name+'.log')).write_text(r.stdout)
    rec = dict(command=cmd, exit=r.returncode)
    evidence['rungs'].setdefault(str(rung),{})[name] = rec
    if r.returncode:
        print(r.stdout[-3000:])
        rec['failure'] = r.stdout[-1500:]
        raise RuntimeError(name)
    return r.stdout

def literal(raw):
    return 'b"'+''.join('\\x%02x'%b for b in raw)+'"'

def quote():
    cli = Path(os.environ['RUST_TREE'])/'contract/cli'
    code = (cli/'src/tests_json.rs').read_text()
    cases = (cli/'tests/it/tests_decl.rs').read_text()
    names = sorted(set(re.findall(r'test \\"([a-zA-Z0-9 -]+)\\"',cases)))
    assert names
    (work/'names.rs').write_text(json.dumps(names))
    (work/'quote.rs').write_text(Path('oracle/quote.rs').read_text()+code[code.index('fn q('):code.index('/// The tests')])
    run(2,'compile_quote','rustc','--edition=2024','-O','quote.rs')
    vectors = run(2,'harvest_quote','./quote')
    saved = Path('oracle/quote.tsv')
    if '--record' in sys.argv: saved.write_text(vectors)
    assert saved.read_text()==vectors
    tests = ''
    for i,line in enumerate(vectors.splitlines()):
        s,t = [bytes.fromhex(x) for x in line.split('\t')]
        tests += f'''\npub fn test_cli_quote_{i}() -> bool:
	var a: FixedArray[u8, {len(t)}]=fixed_new()
	let n=cli_projection_quote(text: {literal(s)}, response: false, edit dst: a.as_mut_slice())
	if n!={len(t)} or not a.as_slice().eq_at(0, {literal(t)}): return false
	var b: FixedArray[u8, {len(t)-1}]=fixed_new()
	return cli_projection_quote(text: {literal(s)}, response: false, edit dst: b.as_mut_slice())==-1
'''
    evidence['quote_vectors']=len(vectors.splitlines())
    return tests

def main():
    evidence['rustc_version']=run(2,'rustc','rustc','--version').strip()
    for f in Path('vendor/base').glob('*.lsrk'):
        newest = sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1]
        assert f.read_bytes()==(newest/f.name).read_bytes()
        print(f,newest.name)
        shutil.copy(f,work)
    from join import join
    src = join(work)
    (work/'projection.lsrk').write_text(src)
    tests = quote()
    (work/'replay.lsrk').write_text(src+tests)
    for rung,name,cmd in [(1,'lean',['build','projection.lsrk','--release','--lean','--static-lib','libprojection.a','--emit-abi','abi']),
                           (2,'replay',['test','replay.lsrk'])]:
        out = run(rung,name,laser,*cmd,'--json')
        print(out[:900])
        evidence['rungs'][str(rung)][name]['report']=json.loads(out)

try:
    main()
finally:
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
