import json, gzip, os, shutil
from link import link
import stage

order = stage.modules + "catalog styles elements entries listing hints lookup vocab projections".split()

def lit(s):
    return 'b"'+''.join({34:'\\"',92:'\\\\',10:'\\n',9:'\\t',13:'\\r'}.get(b,chr(b) if 32<=b<127 else '\\x%02x'%b) for b in s.encode())+'"'

def tests(rows):
    src = ["""fn cli_v_expect(args: Slice[u8], expected: Slice[u8], errors: Slice[u8], code: u32) -> bool:
	facets fuel
	var a: Arena[u8]=arena_new(expected.len+1)
	var b: Arena[u8]=arena_new(errors.len+1)
	for i in 0..<expected.len:
		if not a.push(0): return false
	for i in 0..<errors.len:
		if not b.push(0): return false
	var info: FixedArray[u32,3]=fixed_new()
	let n=cli_vocab_run(args:, edit dst: a.as_mut_slice(), edit err: b.as_mut_slice(), edit info: info.as_mut_slice())
	if n!=as_i64(expected.len) or info[0]!=code or info[1]!=expected.len or info[2]!=errors.len: return false
	return a.as_slice().eq_at(0,expected) and b.as_slice().eq_at(0,errors)
"""]
    for i,(argv,(code,out,errors)) in enumerate(rows):
        args=lit(''.join(a+'\0' for a in argv))
        src.append(f"""pub fn test_cli_vocab_{i}() -> bool:
	facets fuel
	return cli_v_expect(args: {args}, expected: {lit(out)}, errors: {lit(errors)}, code: {code})
""")
    return '\n'.join(src)

def random_inputs(root):
    import random
    rng=random.Random(1116015)
    basic=json.loads((root/'oracle/inputs.json').read_text())
    words=[x[0] for x in basic if len(x)==1 and x[0] and x[0][0]!='-']
    extras=['data-', 'aria-', 'a--b', 'a-b_', 'a-b-1','x-3', '-ø', '--abc','𝄞','a'*4096,'!\n\t"\\\r\f\x01\x08','α','X.Y', 'a-','--help']
    for _ in range(220):
        key=rng.choice(words)
        at=rng.randrange(len(key))
        extras.append(key[:at]+rng.choice(['','-','π','🍊','x','Z','K','\t'])+key[at+rng.randrange(2):])
    rows=[[k] for k in extras]+[['--json',k] for k in extras]
    for _ in range(40):
        rows.append(rng.choices(words+extras+['-h','-x','--json','--all'],k=5))
    return [list(v) for v in sorted(set(map(tuple,rows))-set(map(tuple,basic)))]

def cli(root,work,rust,run,report,bench=False):
    from prepare import prepare
    laser=os.environ['LASER']
    oracle=root/'oracle'
    src=prepare(root,work)
    run(1,laser,'build','tryout.lsrk','--release','--lean','--static-lib','libtryout.a','--emit-abi','tryabi')
    h=work/'h/cli/src'
    h.mkdir(parents=True,exist_ok=True)
    for item,path in [('tryabi',work/'tryabi'),('adapter',work/'adapter'),('../../lib',rust/'contract/lib'),('vocab.rs',rust/'contract/cli/src/vocab.rs'),('vocab',rust/'contract/cli/src/vocab')]:
        if (h/item).is_symlink():(h/item).unlink()
        (h/item).symlink_to(path)
    shutil.copy(oracle/'commands.rs',h)
    shutil.copytree(oracle/'adapter',work/'adapter',dirs_exist_ok=True)
    args=link((work/'build.jsonl').read_text().splitlines(),'contract exact_plan contract_types contract_lower contract_syntax exact_kernel_style serde_json'.split())
    (work/'commands.args').write_text('\n'.join(args)+'\n')
    cmd=['rustc','--edition=2021','-Cpanic=abort','-O','h/cli/src/commands.rs','--cfg','k','-L','.','-lstatic=tryout','@commands.args']
    if bench:
        run(2,*cmd,'--cfg','bench','-Aunreachable_code')
        run(2,'./commands')
        return
    run(2,*cmd)
    keys=json.loads((oracle/'inputs.json').read_text())
    captured=json.loads((oracle/'captured.json').read_text())
    assert all(k in keys for k in captured)
    extra=random_inputs(root)
    (work/'inputs.json').write_text(json.dumps(keys+extra))
    vectors=run(2,'./commands')
    assert vectors.encode()==gzip.decompress((oracle/'commands.jsonl.gz').read_bytes())
    rows=list(map(json.loads,vectors.split('\n')[:-1]))
    assert [r[0] for r in rows]==keys+extra
    report.update(commands=len(rows),captured=len(captured),distinct_captured=len(set(map(tuple,captured))),random_and_boundary=len(extra))
    (work/'vtest.lsrk').write_text(src+'\n'+tests(rows)+'\n'+(oracle/'bounds.lsrk').read_text())
    run(2,laser,'test','vtest.lsrk','--pilot-fuel','500000000')
    run(1,laser,'build','tryout.lsrk','--release','--lean','--target=wasm32','--wasm-export','laser_cli_vocab_run','-o','vocab.wasm')
    result=run(2,'node',oracle/'wasm.js','vocab.wasm',oracle/'commands.jsonl.gz')
    assert result.startswith(str(len(rows))+' ')
    report['wasm_commands']=len(rows)
    # Bypass the command adapter. The native oracle must report the discrepancy.
    (work/'inputs.json').write_text('[["-h"],["--bad"]]')
    (work/'adapter/vocab.rs').write_text('pub fn run(_: &[String]) -> std::process::ExitCode { std::process::ExitCode::SUCCESS }')
    try:
        run(2,*cmd,'-o','bypass')
        run(2,'./bypass',bypass=True)
    finally:
        shutil.copy(oracle/'adapter/vocab.rs',work/'adapter')
