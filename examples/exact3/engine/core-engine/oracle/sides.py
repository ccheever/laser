"""Run the original build script and the effect-only adapter on identical files."""
import json
import os
from pathlib import Path
import subprocess
import itertools


def literal(s):
    return 'b"' + ''.join('\\x%02x' % b for b in s) + '"'


def build_oracles(c):
    compiler = c.run('rustup', 'which', 'rustc', cwd=c.rust).strip()
    dirs = [c.release / 'deps', *c.release.glob('build/*/*/out')]
    args = [a for d in dirs if d.exists() for a in ('-L', d)]
    serde = sorted(c.release.rglob("libserde_json-*.rlib"))
    for lib in serde:
        try:
            subprocess.run([compiler, '--edition=2021', *args, '--extern', f'serde_json={lib}',
                            c.rust / 'engine/core-engine/build.rs', '-o', c.scratch / 'original'],
                           capture_output=True, check=True)
            break
        except subprocess.CalledProcessError as e:
            if lib == serde[-1]:
                raise RuntimeError(e.stderr.decode())
    os.environ['CE_SIDES_RS'] = str(c.abi / 'sides.rs')
    c.run(compiler, '--edition=2021', '-Awarnings', '-L', c.abi, '-lstatic=sides',
          'oracle/adapter/build.rs', '-o', c.scratch / 'replacement')

    # Use the stock visitor unchanged except for its input and watch line.
    stock = (c.rust / 'engine/core-engine/build.rs').read_text()
    body = stock[stock.index('fn sides_visit()'):]
    body = body.replace('fn sides_visit()', 'fn sides_visit(src: &[u8])')
    body = body.replace('    println!("cargo:rerun-if-changed={catalogue}");', '')
    body = body.replace('&fs::read_to_string(catalogue).unwrap()', '&std::io::read_to_string(src).unwrap()')
    generated = c.scratch / 'catalogue.rs'
    generated.write_text(Path('oracle/catalogue.rs').read_text() + '\n' + body)
    c.run(compiler, '--edition=2021', '-O', '-Awarnings', *args, '--extern', f'serde_json={lib}',
          '-L', c.abi, '-lstatic=sides', generated, '-o', c.scratch / 'compare_catalogues')


def error_inputs():
    return [b'', b'[', b'"', b'{"a" 0}', b'[1 2]', b'{"a":1 "b":2}', b'truee',
                b'true false', b'faX', b'!bad', b'"\\q"', b'01', b'1e999', b'"\\u000x"',
                b'"a\rb"', b'{false}', b'"\\udfff"', b'[1,\n]', b'"\\ud800x"', b'\n' * 12,
                b'{"tables":[{"rows":"","name":"N","feature":"\\u03a9"}]}', b'{}', b'{', b'\xff', b'[' * 128,
                b'{"tables":[{"rows":"","name":"N","sparse_extension":true,"feature":"x"}]}']


def cases(c):
    root = c.scratch / "catalogue"
    cwd = root / 'engine/core-engine'
    path = root / 'scene/tables/scene.json'
    out = root / "sides_visit.rs"
    cwd.mkdir(parents=True, exist_ok=True)
    path.parent.mkdir(parents=True, exist_ok=True)
    keys = ('CORE_NO_STD', 'BACK_FENCE', 'DIALOGS')
    env = dict(os.environ, OUT_DIR=str(root))
    for k in keys:
        env.pop('CARGO_CFG_EXACT_' + k, None)

    def invoke(which, mask):
        out.unlink(missing_ok=True)
        flags = {'CARGO_CFG_EXACT_' + k: '' for i, k in enumerate(keys) if mask & (1 << i)}
        p = subprocess.run([c.scratch / which], cwd=cwd, env={**env, **flags}, capture_output=True)
        # Rust's source location differs in the replacement. Compare the
        # complete panic payload, excluding the fixed backtrace note.
        payload = None
        if p.returncode:
            assert b'panicked at ' in p.stderr, p.stderr[-500:]
            payload = p.stderr.split(b'panicked at ', 1)[1].split(b'\n', 1)[1]
            payload = payload.split(b'\nnote: run with ', 1)[0].rstrip(b'\n')
            assert payload
        return p.returncode == 0, p.stdout, out.read_bytes() if out.exists() else None, payload

    actual = (c.rust / 'scene/tables/scene.json').read_bytes()
    path.write_bytes(actual)
    for fault in ('missing env', 'missing input', 'invalid UTF-8', 'missing parent'):
        env["OUT_DIR"] = str(root)
        path.write_bytes(actual)
        if fault == 'missing env':
            del env["OUT_DIR"]
        elif fault == 'missing input':
            path.unlink()
        elif fault == 'invalid UTF-8':
            path.write_bytes(b'{"tables":[],"name":"\xff"}')
        else:
            env["OUT_DIR"] = str(root / "absent")
        result = invoke("original", 0)
        assert not result[0] and result[2] is None
        assert invoke("replacement", 0) == result, fault
    env["OUT_DIR"] = str(root)
    path.write_bytes(actual)
    for mask in range(8):
        result = invoke('original', mask)
        assert result[0] and result[2]
        assert invoke('replacement', mask) == result, mask
    assert result[2] == Path('oracle/sides.txt').read_bytes()
    # Force independent growth of the offset stack, the rendered visitor,
    # and a diagnostic that is too large for the first output reservation.
    dense = b'{"rows":"r","name":"N","sparse_extension":true,"feature":"sdui"}'
    for raw, accepted in [
        (b'{"tables":[' + b','.join([b'null'] * 2048) + b']}', True),
        (b'{"tables":[' + b','.join([dense] * 96) + b']}', True),
        (b'{"tables":[{"rows":"","name":"N","feature":"' + b'z' * 8192 + b'"}]}', False),
        (b' ' * 65536 + b'{"tables":[]}', True),
    ]:
        path.write_bytes(raw)
        expected = invoke('original', 0)
        assert expected[0] == accepted and invoke('replacement', 0) == expected
    samples = [b'{', b'{}', b'{"tables":[]}', b'{"tables":[{},{"rows":"nodes","name":"Node"}]}',
               b'{"tables":[{"rows":"\\u0072","name":"N","extra":"a"}]}',
               b'{"tables":[{"rows":"f","rows":"last","name":"Last"}]}']
    for feature, sparse in itertools.product([None, 'images', 'native', 'admission', 'vectors',
                                              'sdui', 'tier2_text', 'unknown'], [False, True]):
        row = dict(rows='rows', name='Cell', feature=feature, sparse_extension=sparse)
        samples.append(json.dumps(dict(tables=[row]), separators=(',', ':')).encode())
    samples += [b'{"tables":[{"rows":"only"}]}', b'{"tables":[{"name":"only"}]}',
                b'{"tables":[{"rows":8,"name":"X"},{"name":6,"rows":"x"}]}']
    # Keep the two concrete failures found by broadening the parser.
    for raw, accepted in [(b'1e999', False), (b'1e-999', True),
                          (b'['*126+b'0'+b']'*126, True), (b'['*127+b'0'+b']'*127, False)]:
        path.write_bytes(b'{"tables":[],"unused":'+raw+b'}')
        expected = invoke('original', 0)
        assert expected[0] == accepted and invoke('replacement', 0) == expected, raw
    failures = []
    for raw in error_inputs():
        path.write_bytes(raw)
        expected = invoke('original', 0)
        actual = invoke('replacement', 0)
        assert not expected[0] and actual == expected, (raw, expected, actual)
        failures.append([raw.hex(), expected[3].decode()])
    assert failures == json.loads(Path('oracle/sides-failures.json').read_text())
    answers = []
    for src in samples:
        path.write_bytes(src)
        result = invoke('original', 0)
        assert invoke('replacement', 0) == result, (src, result)
        answers.append((src.decode(), result[2].decode() if result[0] else None))
    return answers


def test(c, src):
    build_oracles(c)
    rows = cases(c)
    assert json.dumps(rows, indent=1) + '\n' == Path('oracle/sides.json').read_text()
    replay(c, src, rows)
    results = c.report['rungs'][2]['sides']
    accepted, refused = map(int, c.run(c.scratch / 'compare_catalogues').split())
    assert accepted and refused and accepted + refused >= 1_000_000
    results['generated'] = dict(seed='55cf090b', accepted=accepted, refused=refused)
    results['commands'].append('rustc -O catalogue.rs with stock visitor then compare_catalogues')
    print('generated catalogues', results['generated'], flush=True)


def replay(c, src, rows):
    tests = """
@export_abi
fn test_ce_build_messages() -> bool:
	var a: FixedArray[u8,128]=fixed_new()
	let n=ce_build_request(cursor:2,edit msg:a.as_mut_slice())
	if as_u32(n)!=2 or not sc_eq(a:a.as_slice().take(as_u32(n>>32)),b:b"CARGO_CFG_EXACT_CORE_NO_STD"): return false
	let b=ce_build_request(cursor:3,edit msg:a.as_mut_slice())
	if as_u32(b)!=2 or not sc_eq(a:a.as_slice().take(as_u32(b>>32)),b:b"CARGO_CFG_EXACT_BACK_FENCE"): return false
	let d=ce_build_request(cursor:4,edit msg:a.as_mut_slice())
	if as_u32(d)!=2 or not sc_eq(a:a.as_slice().take(as_u32(d>>32)),b:b"CARGO_CFG_EXACT_DIALOGS"): return false
	let watch=ce_build_request(cursor:7,edit msg:a.as_mut_slice())
	if as_u32(watch)!=1 or not sc_eq(a:a.as_slice().take(as_u32(watch>>32)),b:b"cargo:rerun-if-changed=../../scene/tables/scene.json"): return false
	let p=ce_build_request(cursor:8,edit msg:a.as_mut_slice())
	if as_u32(p)!=3 or not sc_eq(a:a.as_slice().take(as_u32(p>>32)),b:b"../../scene/tables/scene.json"): return false
	let f=ce_build_request(cursor:9,edit msg:a.as_mut_slice())
	return as_u32(f)==4 and sc_eq(a:a.as_slice().take(as_u32(f>>32)),b:b"sides_visit.rs")

@export_abi
fn test_ce_build_cursor() -> bool:
	var a: FixedArray[u8,128]=fixed_new()
	for i in 0..<10:
		let next=ce_build_next(cursor:i,success:false)
		if i>=2 and i<=4:
			if next!=i+1: return false
		else:
			if ce_build_request(cursor:next,edit msg:a.as_mut_slice())!=0: return false
			if ce_build_next(cursor:next,success:true)!=next: return false
	if ce_build_next(cursor:10,success:false)!=10: return false
	if ce_build_next(cursor:2,success:true)!=259: return false
	if ce_build_next(cursor:259,success:true)!=772: return false
	if ce_build_request(cursor:772,edit msg:a.as_mut_slice())!=6: return false
	if ce_build_next(cursor:772,success:true)!=773: return false
	return as_u32(ce_build_request(cursor:6,edit msg:a.as_mut_slice()))==7

@export_abi
fn test_ce_build_policy() -> bool:
	var a: FixedArray[u8,128]=fixed_new()
	for i in 0..<8:
		let r=as_u32(ce_build_step(step:5,present:i,ok:true,edit msg:a.as_mut_slice()))
		if (r==1)!=(i==2 or i==4 or i==6): return false
	if ce_build_step(step:9,present:0,ok:false,edit msg:a.as_mut_slice())!=0: return false
	if ce_build_step(step:10,present:0,ok:true,edit msg:a.as_mut_slice())!=5: return false
	if ce_build_capacity(268435392)!=0 or ce_build_capacity(268435391)!=4294967280: return false
	if ce_build_step(step:0,present:0,ok:true,edit msg:a.as_mut_slice().take_mut(0))!=0: return false
	return true

@export_abi
fn test_ce_short_configuration() -> bool:
	var db: FixedArray[u8,16]=fixed_new()
	var dst: FixedArray[u8,8]=fixed_new()
	let n=ce_cfg(db:db.as_slice(),feature:0,sparse:true,pos:0,edit dst:dst.as_mut_slice())
	return n==SC_SHORT and n!=SC_NONE

fn ce_example(src, expected: Slice[u8], status: i64) -> bool:
	facets fuel
	var db: FixedArray[u8,512]=fixed_new()
	var refs: FixedArray[u32,64]=fixed_new()
	var dst: FixedArray[u8,512]=fixed_new()
	db[0]=34
	let n=ce_sides(src:,edit db:db.as_mut_slice(),edit refs:refs.as_mut_slice(),edit dst:dst.as_mut_slice())
	if n!=status: return false
	if n<0: return true
	if not sc_eq(a:dst.as_slice().take(expected.len),b:expected): return false
	return ce_sides(src:,edit db:db.as_mut_slice(),edit refs:refs.as_mut_slice(),edit dst:dst.as_mut_slice().take_mut(expected.len-1)) == -1
"""
    tests += r"""
@export_abi
fn test_ce_catalogue_stop() -> bool:
	facets fuel
	var db: FixedArray[u8,48]=fixed_new()
	var refs: FixedArray[u32,4]=fixed_new()
	refs[0]=17
	refs[1]=19
	if ce_catalogue(s:b"[]",edit dst:db.as_mut_slice().take_mut(1),edit refs:refs.as_mut_slice())!=0-5: return false
	if refs[0]!=17: return false
	if ce_catalogue(s:b"[",edit dst:db.as_mut_slice(),edit refs:refs.as_mut_slice())!=0-2: return false
	return refs[0]==1 and refs[1]==19 and db[10]==0

@export_abi
fn test_ce_catalogue_capacity() -> bool:
	facets fuel
	var db: FixedArray[u8,48]=fixed_new()
	var refs: FixedArray[u32,4]=fixed_new()
	if ce_catalogue(s:b"[]",edit dst:db.as_mut_slice().take_mut(0),edit refs:refs.as_mut_slice())!=0-5: return false
	if ce_catalogue(s:b"[]",edit dst:db.as_mut_slice(),edit refs:refs.as_mut_slice().take_mut(0))!=0-6: return false
	if ce_catalogue(s:b"[]",edit dst:db.as_mut_slice().take_mut(9),edit refs:refs.as_mut_slice())!=0-5: return false
	if ce_catalogue(s:b"[]",edit dst:db.as_mut_slice().take_mut(10),edit refs:refs.as_mut_slice().take_mut(1))!=0: return false
	if ce_catalogue(s:b"[true]",edit dst:db.as_mut_slice().take_mut(14),edit refs:refs.as_mut_slice())!=0-5: return false
	if ce_catalogue(s:b"[true]",edit dst:db.as_mut_slice().take_mut(15),edit refs:refs.as_mut_slice().take_mut(2))!=0: return false
	if ce_catalogue(s:b"\"\"",edit dst:db.as_mut_slice().take_mut(5),edit refs:refs.as_mut_slice())!=0-5: return false
	if ce_catalogue(s:b"\"\"",edit dst:db.as_mut_slice().take_mut(6),edit refs:refs.as_mut_slice())!=0: return false
	return ce_catalogue(s:b"\"a\"",edit dst:db.as_mut_slice().take_mut(6),edit refs:refs.as_mut_slice())==0-5

"""
    for n in (63, 64, 126, 127):
        value = b'{"tables":[],"unused":' + b'['*n + b'0' + b']'*n + b'}'
        tests += f"""
@export_abi
fn test_ce_catalogue_depth_{n}() -> bool:
	facets fuel
	var db: FixedArray[u8,2048]=fixed_new()
	var refs: FixedArray[u32,160]=fixed_new()
	return ce_catalogue(s:{literal(value)},edit dst:db.as_mut_slice(),edit refs:refs.as_mut_slice())=={0 if n<127 else '0-2'}
"""
    # An object with a longer key that has the query as its prefix must miss.
    prefix = literal(b'{"tables_extra":[]}')
    tests += f"""
@export_abi
fn test_ce_field_length() -> bool:
	facets fuel
	return ce_example(src:{prefix},expected:b"",status:-2)
"""
    for i, (s, result) in enumerate(rows):
        if result is None:
            code = -2 if i < 2 else (-4 if 'true' in s else -3)
        else:
            code = len(result.encode())
        tests += f'\n@export_abi\nfn test_ce_catalogue_{i}() -> bool:\n\tfacets fuel\n'
        tests += f'\treturn ce_example(src:{literal(s.encode())},expected:{literal((result or "").encode())},status:{code})\n'
    tests += '\n' + Path('oracle/failures_test.lsrk').read_text()
    failures = json.loads(Path('oracle/sides-failures.json').read_text())
    for i, (hex_bytes, expected) in enumerate(failures):
        tests += f"""
@export_abi
fn test_ce_render_error_{i}() -> bool:
	facets fuel
	return ce_test_failure(src:{literal(bytes.fromhex(hex_bytes))},expected:{literal(expected.encode())})
"""
    entry = c.replay('sides', src, tests, [
        ('loan kind', 'if status==0-6: return ce_build_grow(room:refs.len,kind:2)', 'if status==0-6: return ce_build_grow(room:refs.len,kind:3)'),
        ('loan ceiling', 'if room>=4294967293:', 'if room>4294967293:'),
        ('loan doubling', 'next=room*2', 'next=room+1'),
        ('image error', 'if n>=dst.len: return -5', 'if n>=dst.len: return -2'),
        ('error buffer', 'n>64 and n<=report.len-4', 'n>64 and n<report.len-4'),
        ('failure offset', 'number:count-first', 'number:count'),
        ('line numbering', 'var line: u32=1', 'var line: u32=0'),
        ('panic payload', 'if tag==16: return sc_copy', 'if tag==17: return sc_copy'),
        ('error feature', 's:b"sparse "', 's:b"extra "'),
        ('directory failure', 's:b"Cargo output directory"', 's:b"output directory"'),
        ('failure length', 'value:stop-4', 'value:stop-3'),
        ('unfinished array', 'event>=16: return -2', 'event>16: return -2'),
        ('array close', 'if event==2 or event==4:', 'if event==2 or event==3:'),
        ('terminal status', 'event==0 and count==1', 'event==0 and count==0'),
        ('collection bytes', 'if dst.len-n<9:', 'if dst.len-n<=9:'),
        ('string bytes', 'if dst.len-n<5:', 'if dst.len-n<=5:'),
        ('failure latch', 'return cursor|2048', 'return cursor'),
        ('environment flags', '1<<(step+6)', '1<<(step+5)'),
        ('skip dialogs', 'step==4 and (cursor&512)!=0', 'step==4 and (cursor&512)==0'),
        ('output path', '0xffffffff00000000)|7','0xffffffff00000000)|2'),
        ('field length', 'if db.read_u32_le(k+1)==key.len:', 'if true:'),
        ('watch catalogue', 'if step==7: n=sc_copy', 'if false: n=sc_copy'),
        ('nodes', 'value:b"nodes"', 'value:b"node"'),
        ('fence', '(present&6)!=0', '(present&2)!=0'),
        ('sparse', 'if sparse:\n\t\tif absent:', 'if not sparse:\n\t\tif absent:'),
        ('feature', 'b"images"', 'b"image"'),
        ('unknown', 'return -3\n', 'return -4\n'),
        ('short cfg', 'if absent: return sc_copy', 'if not absent: return sc_copy'),
        ('short buffer', 'if pos==SC_SHORT: return -1\n\treturn as_i64(pos)', 'if pos==SC_SHORT: return -2\n\treturn as_i64(pos)'),
        ('cancel', 'if not ok: return 0', 'if not ok: return 1'),
    ])
    entry.update(retry_fixtures=4, failure_messages=len(failures), synthetic_catalogues=len(rows), full_catalogue_flag_combinations=8, host_failures=4,
                 full_catalogue_output_bytes=Path('oracle/sides.txt').stat().st_size)
    entry['commands'].append('rustc build.rs and oracle/adapter/build.rs then compare effects in oracle/sides.py')
