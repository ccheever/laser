import json, os, platform, re, subprocess
from pathlib import Path
group = Path(os.environ["GROUP"])
src = Path("content.lsrk").read_text()
vectors = Path("vectors").read_text()
tests = []
def literal(h):
    return 'b"' + ''.join('\\x%02x'%b for b in bytes.fromhex(h)) + '"'
import commands
helper, tests = commands.replay(vectors.splitlines(),literal)
for i, line in enumerate(vectors.splitlines()):
    if not line.startswith("hash "): continue
    op, expected, raw = line.split(' ')
    assert op == 'hash'
    tests.append(f'pub fn test_gc_content_hash_{i}() -> bool:\n\treturn gc_content_hash({literal(raw)})=={expected}\n')
import looks
helper+=(group/"oracle/rows.lsrk").read_text()
tests+=looks.replay(vectors.splitlines(),literal)
import lifecycle
library, *private=(group/"oracle/lifecycle.lsrk").read_text().split("pub fn test_gc_content_private_")
helper+=library
tests+=lifecycle.replay(vectors.splitlines())
tests.append("pub fn test_gc_content_private_"+private[0])
import descriptions
tests+=descriptions.replay(vectors.splitlines(),literal)
tests.append(descriptions.eligible(vectors.splitlines()))
tests.extend("pub fn test_gc_content_private_"+case for case in private[1:])
for line in vectors.splitlines():
    if line.startswith("decimal "):
        _,bits,raw=line.split()
        tests.append(f'''pub fn test_gc_content_decimal_{len(tests)}() -> bool:
	var dst: FixedArray[u8, 384]=fixed_new()
	let n=gc_content_decimal(edit dst: dst.as_mut_slice(), pos: 0, bits: {bits})
	return n=={len(raw)//2} and dst.as_slice().eq_at(0, {literal(raw)})
''')
tests.extend("pub fn test_gc_content_private_"+case for case in (group/"oracle/limits.lsrk").read_text().split("pub fn test_gc_content_private_")[1:])
import audit
tests+=audit.replay(vectors.splitlines())
tests.extend("pub fn test_gc_content_private_"+case for case in (group/"oracle/audit.lsrk").read_text().split("pub fn test_gc_content_private_")[1:])
tests+=descriptions.diagnostics(vectors.splitlines(),literal)
tests.append(descriptions.cursor(vectors.splitlines(),literal))
tests.append(descriptions.scope())
tests.append((group/"oracle/row_end.lsrk").read_text())
for line in vectors.splitlines():
    if not line.startswith("refusal "): continue
    _,code,name,a,b,raw=line.split()
    size=len(raw)//2
    args=f'code: {code}, resource: {literal(name)}, a: {a}, b: {b}'
    tests.append(f'''pub fn test_gc_content_refusal_{code}() -> bool:
	var dst: FixedArray[u8, {size}]=fixed_new()
	if gc_content_refusal({args}, edit dst: dst.as_mut_slice().take_mut({size-1}))!=GC_CONTENT_NONE: return false
	if gc_content_refusal({args}, edit dst: dst.as_mut_slice())!={size}: return false
	return dst.as_slice().eq_at(0, {literal(raw)})
''')
tests.append('''pub fn test_gc_content_refusal_limits() -> bool:
	var dst: FixedArray[u8, 18]=fixed_new()
	if gc_content_digest_text(edit dst: dst.as_mut_slice(),pos: 19,digest: 0)!=GC_CONTENT_NONE: return false
	if gc_content_digest_text(edit dst: dst.as_mut_slice(),pos: 1,digest: 0)!=GC_CONTENT_NONE: return false
	if gc_content_digest_text(edit dst: dst.as_mut_slice(),pos: 0,digest: 0)!=18: return false
	if not dst.as_slice().eq_at(0,b"0x0000000000000000"): return false
	return gc_content_refusal(code: 500,resource: b"",a: 0,b: 0,edit dst: dst.as_mut_slice())==GC_CONTENT_NONE
''')
tests.extend('pub fn test_gc_content_'+s for s in (group/"oracle/roots_test.lsrk").read_text().split('pub fn test_gc_content_')[1:])
for line in vectors.splitlines():
    if not line.startswith("maker "): continue
    _,count,fill,digest,size=line.split()
    tests.append(f'''pub fn test_gc_content_open_blob_{count}_{fill}() -> bool:
	var data: FixedArray[u8, {size}]=fixed_new()
	let small=gc_content_blob_history(kind: 7, setup: {count}, current: 0xffffffff, value: {fill}, edit bytes: data.as_mut_slice().take_mut({int(size)-1}))
	if small.code!=8: return false
	let result=gc_content_blob_history(kind: 7, setup: {count}, current: 0xffffffff, value: {fill}, edit bytes: data.as_mut_slice())
	if result.code!=0 or result.count!={size} or result.digest!={digest}: return false
	if data.as_slice().read_u32_le(0)!={count} or data[4]!={fill} or data[{int(size)-1}]!={fill}: return false
	return gc_content_owned_digest(kind: 7, value: data.as_slice())=={digest}
''')
for line in vectors.splitlines():
    if not line.startswith("sealed "): continue
    _,kind,setup,current,fill,digest,n,first,last,setups,opens,loads=line.split()
    assert [setups,opens,loads]==['1','0','0']
    tests.append(f'''pub fn test_gc_content_sealed_{setup}_{fill}() -> bool:
	var data: FixedArray[u8, {int(n)+4}]=fixed_new()
	let r=gc_content_blob_history(kind: {kind}, setup: {setup}, current: {current}, value: {fill}, edit bytes: data.as_mut_slice())
	if r.code!=0 or r.digest!={digest} or r.id!={kind} or r.count!={int(n)+4}: return false
	if data.as_slice().read_u32_le(0)!={n} or data[4]!={first} or data[{int(n)+3}]!={last}: return false
	return gc_content_hash(data.as_slice())==r.digest
''')
import closed
tests+=closed.ordinary(vectors.splitlines(),literal)
tests.extend('pub fn test_gc_content_'+s for s in (group/"oracle/ordinary_test.lsrk").read_text().split('pub fn test_gc_content_')[1:])
tests.append(closed.registration(vectors.splitlines(),literal))
tests.append((group/"oracle/registered_test.lsrk").read_text())
edge_helper, edge_tests = commands.edges(vectors.splitlines(), literal)
helper += edge_helper
tests += edge_tests
import fragments
tests += fragments.replay(vectors.splitlines(), literal)
tests.append((group/"oracle/print.lsrk").read_text())
tests.append((group/"oracle/seeds.lsrk").read_text())
tests.append(lifecycle.seed_reuse(vectors.splitlines()))
tests.append((group/"oracle/resource_test.lsrk").read_text())
tests.append((group/"oracle/style_test.lsrk").read_text())
tests += looks.errors(vectors.splitlines(), literal)
tests.append((group/"oracle/look_error_test.lsrk").read_text())
tests.append((group/"oracle/tracking_test.lsrk").read_text())
import published
tests.append((group/"oracle/restore_test.lsrk").read_text())
tests += published.restore(vectors.splitlines())
for unit in ("builder", "catalog", "decoding", "scopes"):
    tests.append((group/f"oracle/{unit}_test.lsrk").read_text())
if os.environ.get("CONTENT_VECTOR_TEST")=="1":
    tests.append((group/"oracle/sample-budget.lsrk").read_text())
    tests.extend("pub fn test_gc_content_private_"+case for case in (group/"oracle/guards.lsrk").read_text().split("pub fn test_gc_content_private_")[1:])
code = src + helper + ''.join(tests)
def run(name, code):
    Path(name+'.lsrk').write_text(code)
    p = subprocess.run([os.environ['LASER'],'test',name+'.lsrk','--native-timeout-ms','3600000'],capture_output=True,text=True)
    log = p.stdout+p.stderr
    Path(name+'.log').write_text(log)
    print(log[-800:])
    return p.returncode, log
rc,log = run('cases',code)
assert not rc and f'{len(tests)}/{len(tests)} passed' in log
if os.environ.get("CONTENT_VECTOR_TEST")=="1": raise SystemExit(0)
import mutations
rc,log=run('mutant',mutations.mutants(src+helper,tests))
failed=set(map(int,re.findall(r'FAIL test_gc_content_seed_(\d+)',log)))
assert rc and failed==set(range(len(mutations.faults))),set(range(len(mutations.faults)))-failed
def lean(target):
    x=json.loads(Path(target+'.json').read_text())
    assert x['ok'] and x['lean_certify_ok'] and x['verification_mode']=='lean4'
    n=x['lean_approved_sites']
    return dict(approved=n,residual=x['lean_total_sites']-n)
receipt=dict(host=platform.platform(),exact3=Path("exact3-pin").read_text().strip(),rustc=Path("rustc-version").read_text().strip(),
    compiler=Path("compiler-pin").read_text().strip(),
    rung1=dict(command='laser verify --lean and laser build --lean --release',native64=lean('native64'),wasm32=lean('wasm32')),
    rung2=dict(command='cargo build --offline --locked -p exact-game-core, rustc oracle/reference.rs, laser test cases.lsrk and mutant.lsrk',passed=len(tests),wasm_calls=int(Path("wasm.count").read_text()),mutations=len(mutations.faults)))
Path("differential.json").write_text(json.dumps(receipt,indent=2)+'\n')
