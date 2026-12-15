from pathlib import Path
import json, os, platform, shutil, subprocess, sys
env = os.environ
root = Path.cwd()
rust = Path(env['RUST_TREE'])
w = Path(env['TMPDIR'])
laser = env['LASER']
sdk = sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
if sdk:
    env['SDKROOT'] = str(sdk[-1])
def run(*args):
    print(*args, flush=True)
    return subprocess.check_output(args, cwd=w, text=True)

def hooks():
    code = (rust/'apple/tool/src/build/seed_patches.rs').read_text()
    (w/'original.rs').write_text(code[code.index('pub(super) fn emit_release'):code.index('#[cfg(test)]')])
    shutil.copy('oracle/hooks.rs', w)
    run('rustc','--edition=2021','hooks.rs','-o','hooks')
    result = run('./hooks')
    vector = Path('oracle/hooks.txt')
    if not vector.exists(): vector.write_text(result)
    assert vector.read_text()==result
    tests = ''
    for i, data in enumerate(result.splitlines()):
        name = ['session_stubs','image_stub'][i%2]
        size = len(json.loads(data))
        tests += f'''
pub fn test_hooks_{i}() -> bool:
	var buf: FixedArray[u8,512]=fixed_new()
	buf[0]=13
	let n=at_emit_release_{name}(emit: {str(i>1).lower()}, edit dst: buf.as_mut_slice().take_mut({max(0,size-1)}))
	if n != -{size} or buf[0]!=13: return false
	let m=at_emit_release_{name}(emit: {str(i>1).lower()}, edit dst: buf.as_mut_slice().take_mut({size}))
	return m=={size} and buf.as_slice().eq_at(0,b{data})
'''
    return tests
tests = hooks()
(w/'seeds.lsrk').write_text(Path('hooks.lsrk').read_text()+tests)
verify = run(laser,'verify','seeds.lsrk','--lean','--json')
print(verify[:600])
replay = run(laser,'test','seeds.lsrk','--json')
print(replay[:600])
Path('evidence.json').write_text(json.dumps(dict(rust=env['EXACT3_PIN'],compiler=env['K_PIN'],host=platform.platform(),rustc=run('rustc','--version').strip(),verify=json.loads(verify),tests=json.loads(replay)),indent=2)+'\n')
