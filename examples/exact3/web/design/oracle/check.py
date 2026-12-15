import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'

def run(*args, cwd=work):
    print('>', *args, flush=True)
    result = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE)
    if result.returncode:
        print(result.stdout[-2500:])
        raise SystemExit(result.returncode)
    return result.stdout

def harvest():
    tree = Path(os.environ['RUST_TREE']).resolve()
    tokens = (tree/'web/src/tokens.rs').read_text()
    (work/'private.rs').write_text(tokens[tokens.index('pub(crate) fn retained'):tokens.index('type StoredScripts')])
    shutil.copy(root/'oracle/retained.rs',work)
    run('rustc','--edition=2021','-O','retained.rs')
    data = run('./retained')
    path = root/'oracle/retained.tsv'
    if mode == 'record':
        path.write_text(data)
    assert data and data == path.read_text()

def cases():
    for line in (root/'oracle/retained.tsv').read_text().splitlines():
        flat, js = line.split('\t')
        js = js.replace("\\'", "'")
        yield f'''pub fn test_web_design_region_{flat}() -> bool:
	let js=b"{js}"
	var buf: FixedArray[u8, 256]=fixed_new()
	if web_design_retained(flat: {flat}, edit dst: buf.as_mut_slice().take_mut(js.len-1))!=-1: return false
	if web_design_retained(flat: {flat}, edit dst: buf.as_mut_slice().take_mut(js.len))!=as_i64(js.len): return false
	return buf.as_slice().eq_at(0, js)
'''
    yield '''pub fn test_web_design_region_tag() -> bool:
	var buf: FixedArray[u8, 256]=fixed_new()
	return web_design_retained(flat: 2, edit dst: buf.as_mut_slice())==-3
'''

def main():
    src = '\n'.join(p.read_text() for p in sorted(root.glob('*.lsrk')))
    (work/'design.lsrk').write_text(src)
    if mode != 'replay':
        harvest()
        log = run(laser,'verify','design.lsrk','--lean')
        (work/'verify.log').write_text(log)
        approved,total = map(int,re.search(r'LEAN CHECKED .*?(\d+)/(\d+) sites',log).groups())
        print(approved,total)
    tests = list(cases())
    (work/'tests.lsrk').write_text(src+'\n'+'\n'.join(tests))
    result = json.loads(run(laser,'test','tests.lsrk','--json'))
    print(result)
    assert result['ok'] and result['passed']==len(tests) and len(result['arms'])==3
    if mode == 'replay': return
    evidence = dict(compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
                    rustc=run('rustc','--version').strip(),host=platform.platform(),
                    rung1=dict(command='laser verify design.lsrk --lean',
                               approved=approved,residual=total-approved),
                    replay=dict(command='laser test tests.lsrk --json',**result))
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__ == '__main__':
    main()
