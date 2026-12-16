import json, os, platform, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
d = Path(tempfile.mkdtemp())
laser = os.environ['LASER']
commands = []
def run(*args, cwd=d):
    cmd = list(map(str,args))
    line = ' '.join(cmd).replace(str(root), '$ROOT')
    for key in ('LASER','RUST_TREE','CARGO_TARGET_DIR','TMPDIR'):
        if key in os.environ:
            line = line.replace(os.environ[key], '$'+key)
    commands.append(line)
    return subprocess.check_output(cmd, cwd=cwd, text=True)

def test(file):
    result = json.loads(run(laser,'test',file,'--json'))
    assert result['ok'] and result['passed'] and not result['failed']
    assert set(result['arms']) == {'native-o3','native-asan-ubsan','pilot'}
    assert [(x['path'],x['status']) for x in result['entries']] == [(file,'complete')]
    return result['passed']

version = run(laser,'--version').strip()
assert 'git='+os.environ['K_PIN'] in version
report = dict(host=platform.platform(),compiler=version,exact3=os.environ['EXACT3_PIN'],
              rustc=run('rustc','--version').strip(), commands=commands)
if 'replay' not in sys.argv:
    rust = Path(os.environ['RUST_TREE'])
    run('cargo','build','--release','--offline','--locked','-p','exact-module-registry',cwd=rust)
    run('rustc',root/'oracle/cli.rs','-o','capture')
    observed = run('./capture',Path(os.environ['CARGO_TARGET_DIR'])/'release/export-declarations')
    assert observed == Path('oracle/cli.txt').read_text()
body = Path('main.lsrk').read_text()
tests = Path('oracle/main_tests.lsrk').read_text()
for line in Path('oracle/cli.txt').read_text().splitlines():
    argc, msg = line.split(' ',1)
    tests += f'''
@export_abi
pub fn test_usage_{argc}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,128]=fixed_new()
	let want=b{msg}
	let n=mr_main(argc: {argc}, finished: false, errors: b"", edit dst: dst.as_mut_slice())
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
'''
(d/'registry.lsrk').write_text(body)
(d/'cases.lsrk').write_text(body+tests)
report['rung2'] = dict(passed=test('cases.lsrk'))
if 'replay' in sys.argv: sys.exit()
proof = json.loads(run(laser,'verify','registry.lsrk','--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
n = proof['lean_approved_sites']
report['rung1'] = dict(approved=n,residual=proof['lean_total_sites']-n)
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
