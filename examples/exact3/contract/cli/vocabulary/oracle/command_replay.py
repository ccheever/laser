import json, gzip, os, shutil
from link import link
import stage, views, bypass

order = stage.modules + "catalog styles elements entries listing hints lookup vocab projections views".split()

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
    bypass.traced(root,work,h)
    cmd.append("--cfg")
    cmd.append("trace_k")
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
    projections=sections(root,work,rust,run,False)
    report['sections']=len(projections.split('pub fn test_cli_section_'))-1
    projections+='\n'+views.tests(root,rust,lit)
    generated(root,work,rust,run,report)
    (work/'vtest.lsrk').write_text(src+'\n'+projections+'\n'+tests(rows)+'\n'+(oracle/'bounds.lsrk').read_text())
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
        (work/'adapter/vocab.rs').write_text('pub use crate::vocab::run;')
        run(2,*cmd,'-o','substitute')
        run(2,'./substitute',bypass=True)
    finally:
        shutil.copy(oracle/'adapter/vocab.rs',work/'adapter')

def generated(root,work,rust,run,report):
    h=work/'h/cli/src'
    for item in ['generated.rs','commands.rs']:shutil.copy(root/'oracle'/item,h)
    link=h/'../../reference'
    if link.is_symlink():link.unlink()
    link.symlink_to(rust/'contract/reference')
    s=(rust/'contract/cli/src/functions.rs').read_text()
    (h/'raw_functions.rs').write_text(s+'\npub fn reference_names(s:&str)->Vec<String>{names(s)}\n')
    run(2,'rustc','--edition=2021','-Cpanic=abort','-O','h/cli/src/commands.rs','--cfg','k','--cfg','generated','-Aunreachable_code','-L','.','-lstatic=tryout','@commands.args','-o','generated')
    report['generated']=run(2,'./generated').strip()
    assert report['generated'].startswith('generated 1000000 per reader')

def sections(root,work,rust,run,capture):
    h=work/'sections/cli/src'
    h.mkdir(parents=True,exist_ok=True)
    for path in ['lib','reference']:
        p=h/'../../'/path
        if p.is_symlink():p.unlink()
        p.symlink_to(rust/'contract'/path)
    src=rust/'contract/cli/src'
    shutil.copytree(src/'vocab',h/'vocab',dirs_exist_ok=True)
    (h/'vocab.rs').write_text((src/'vocab.rs').read_text()+'\npub fn projected()->Vec<String>{card::projected()}\n')
    with (h/'vocab/card.rs').open('a') as out:out.write('\n'+(root/'oracle/sections.rs').read_text())
    (h/'sections.rs').write_text('mod vocab; fn main(){println!("{}",serde_json::to_string(&vocab::projected()).unwrap())}\n')
    run(2,'rustc','--edition=2021','-Cpanic=abort','-O','sections/cli/src/sections.rs','-Adead_code','@commands.args','-o','read_sections')
    data=run(2,'./read_sections')
    ref=root/'oracle/sections.json'
    if capture:ref.write_text(data)
    assert data==ref.read_text()
    return section_tests(json.loads(data))

def section_tests(values):
    cases=[]
    for i,s in enumerate(values):
        n=len(s.encode())
        cases.append(f"""pub fn test_cli_section_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{n}]=fixed_new()
	if cli_vocab_section(kind: {i}, edit dst: dst.as_mut_slice())!={n}: return false
	return dst.as_slice().eq_at(0,{lit(s)})
""")
    return '\n'.join(cases)

def failures(root,work,run):
    # Keep the smallest relevant command subset so each failure is attributable.
    from prepare import prepare
    src=prepare(root,work)
    with gzip.open(root/'oracle/commands.jsonl.gz','rt') as f:
        rows=[v for v in map(json.loads,f) if v[0] in (['every','after','every','tabs','tabs'],['--json','slice','paddin'],['--bad'],['paddin'],['tabs'],['every'],['slice'])]
    checks=tests(rows)+'\n'+(root/'oracle/bounds.lsrk').read_text()
    faults=[
        ('streams','info[at]=as_u32(w.n)','info[at]=as_u32(ew.n)'),
        ('status','exit_code=1','exit_code=0'),
        ('json','b"--json"): return 1','b"--json"): return 2'),
        ('recipe','(seen&bit)!=0','(seen&bit)==0'),
        ('concept','(shown.concepts&bit)!=0','(shown.concepts&bit)==0'),
        ('overflow','if w.n>4294967295: return -3','if w.n>4294967295: return -1'),
    ]
    for name,old,new in faults:
        assert src.count(old)==1,old
        target='fault_'+name+'.lsrk'
        (work/target).write_text(src.replace(old,new)+'\n'+checks)
        run(2,os.environ['LASER'],'test',target,'--pilot-fuel','500000000',mutant=True)
