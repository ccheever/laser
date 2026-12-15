import json, os, platform, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
crate = Path(os.environ['RUST_TREE']) / 'contract/cli'
laser = os.environ['LASER']
log = []
def run(*args):
    cmd = ' '.join(map(str,args)).replace(laser,'$LASER')
    print(cmd)
    result = subprocess.run(args,cwd=work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[:1500])
    log.append(dict(command=cmd,code=result.returncode,output=result.stdout[:700]))
    result.check_returncode()
    return result.stdout

def literal(s):
    return 'b"' + ''.join('\\x%02x'%c for c in s) + '"'

def vectors():
    src = (crate/'src/lean.rs').read_text()
    (work/'original.rs').write_text(src[src.index('pub fn string('):src.index('/// A type as')])
    for f in (root/'oracle/harvest.rs',crate/'tests/it/shared_derives.rs'):
        shutil.copy(f,work)
    run('rustc','--edition=2024','-O','harvest.rs')
    out = run('./harvest')
    target = root/'oracle/literals.tsv'
    if '--record' in sys.argv:
        target.write_text(out)
    assert out == target.read_text()
    tests = ''
    for i,line in enumerate(out.splitlines()):
        a,b = map(bytes.fromhex,line.split('\t'))
        tests += f'''pub fn test_cli_literal_{i}() -> bool:
	var buf: FixedArray[u8,{len(b)+1}]=fixed_new()
	let s={literal(a)}
	if cli_string(s:, edit dst: buf.as_mut_slice().take_mut({len(b)-1}))!=-1: return false
	if buf[0]!=0: return false
	if cli_string(s:, edit dst: buf.as_mut_slice().take_mut({len(b)}))!={len(b)}: return false
	if cli_string(s:, edit dst: buf.as_mut_slice())!={len(b)}: return false
	return buf[{len(b)}]==0 and buf.as_slice().eq_at(0,{literal(b)})
'''
    return tests + '''pub fn test_cli_bad_utf8() -> bool:
	var buf: FixedArray[u8,8]=fixed_new()
	return cli_string(s: b"\\xff", edit dst: buf.as_mut_slice())==-2 and buf[0]==0
'''

def main():
    evidence = dict(host=platform.platform(),compiler_pin=os.environ['K_PIN'],
        exact3_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version').strip(),commands=log)
    tests = vectors()
    base = Path('vendor/base/text.lsrk').read_bytes()
    assert base == sorted(Path('../../../base/snapshot').glob('*/text.lsrk'))[-1].read_bytes()
    shutil.copy('vendor/base/text.lsrk',work)
    source = 'from "text.lsrk" import base_validate\n'+Path('literal.lsrk').read_text()
    (work/'proof.lsrk').write_text(source)
    (work/'replay.lsrk').write_text(source+tests)
    run(laser,'verify','proof.lsrk','--lean')
    run(laser,'test','replay.lsrk','--json')
    evidence['tests']=tests.count('pub fn test_')
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
main()
