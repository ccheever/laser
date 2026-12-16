"""Install the ABI adapter into an isolated copy, leaving tests untouched."""
import json,re,shutil,os
from pathlib import Path

def install(run,root,game,work):
    tree=work/'overlay'
    tree.mkdir(exist_ok=True)
    for sibling in game.parent.iterdir():
        if sibling.name in ('.git','target','game'): continue
        dest=tree/sibling.name
        if not dest.exists() and not dest.is_symlink(): dest.symlink_to(sibling)
    local=tree/'game'
    if local.exists(): shutil.rmtree(local)
    shutil.copytree(game,local,symlinks=True,dirs_exist_ok=True,ignore=shutil.ignore_patterns('target','.git'))
    crate=local/'fx'
    dst=crate/'src'
    shutil.rmtree(dst)
    dst.mkdir()
    for file in Path('oracle/adapter').glob('*.rs'):
        shutil.copy(file,dst/file.name)
    (dst/'ct.rs').write_text(run('python3',root/'oracle/adapter/const.py'))
    for src,name in [('native/fx','abi'),('store/store','store')]:
        shutil.copy(work/(src+'.rs'),dst/(name+'.rs'))
        run('clang','-O3','-ffp-contract=off','-std=c11','-c',src+'.c','-o',name+'.o')
    run('ar','rcs','libfxk.a','abi.o','store.o')
    (crate/'build.rs').write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("FX_LIB"));
        println!("cargo:rustc-link-lib=static=fxk");
        println!("cargo:rerun-if-changed={}/libfxk.a",env!("FX_LIB"));
    }''')
    os.environ['FX_LIB']=str(work)
    shutil.copy(work/'components.rs',dst)
    for n in ('full','local','definition'):
        shutil.copy(work/(n+'.wgsl'),dst)
    for n in ('vertex','picture'):
        shutil.copy(Path('shaders',n),dst/(n+'.wgsl'))
    defs='pub const TEXT:&str=include_str!("definition.wgsl");\n'
    for name,args,ret in re.findall(r'pub fn (fx_\w+)\((.*?)\)->(\w+):',(work/'part3.lsrk').read_text()):
        params=','.join(a.split(':')[0] for a in args.split(','))
        defs+=f'pub fn {name}({args})->{ret}{{crate::abi::{name}({params}).unwrap()}}\n'
    (dst/'definition.rs').write_text(defs)
    msg='use crate::Refusal;\npub const fn error(tag:u32,effect:&\'static str)->Refusal{let (code,field,fix)=match tag{\n'
    for line in Path('refusals.tsv').read_text().splitlines():
        i,*v=line.split('\t')
        msg+=f'{i}=>('+','.join(map(json.dumps,v))+'),\n'
    msg+='_=>panic!("invalid refusal")}; Refusal{code,field,fix,effect,rates:None}}'
    (dst/'refusal.rs').write_text(msg)
    for file in [*(game/'fx/tests').rglob('*.rs'),*(game/'fx/examples').rglob('*.rs')]:
        assert file.read_bytes()==(local/file.relative_to(game)).read_bytes()
    return local

def integrated(run,root,game,work,section):
    local=install(run,root,game,work)
    generated_text(run,root,game,work,section)
    if os.getenv('FX_SERIAL'):
        reference=rust_cases(run,game,work,True)
        replayed=rust_cases(run,game,work,False)
    else:
        from concurrent.futures import ThreadPoolExecutor
        with ThreadPoolExecutor(max_workers=1) as pool:
            baseline=pool.submit(rust_cases,run,game,work,True)
            replayed=rust_cases(run,game,work,False)
            reference=baseline.result()
    assert reference==replayed,set(reference)^set(replayed)
    section['reference']=len(reference)
    section['fx']=dict(passed=len(replayed),ignored=0)
    section['cases']=reference
    print('fx',section['fx'],flush=True)
    examples=work/'cargo/debug/examples'
    values=Path('oracle/vectors/values.txt').read_text()
    output=run(examples/'reading',cwd=local).splitlines()
    assert len(output)==3 and output[0]=='digest '+values.splitlines()[0],output
    for line,count in zip(output[1:],(2880,16384)):
        assert line.startswith(f'native {count} ') and line.endswith(f' us/frame {64*count} bytes/frame'),line
    assert run('python3',root/'oracle/example.py',examples)==values
    section['examples']=dict(reading=output,reading_wasm_host=values.splitlines())
    # Exercise public constructors directly, including values outside table validation.
    shutil.copy(root/'oracle/wide.rs',local/'fx/examples/fx_limits.rs')
    args=['cargo','run','--offline','--locked','-p','exact-game-fx','--target-dir',work/'cargo','--example','fx_limits','--']
    vectors=root/'oracle/vectors'
    wide,regions=map(int,run(*args,vectors/'wide.bin',vectors/'regions.bin',vectors/'rounding.bin',vectors/'ties.bin',cwd=local).split())
    assert wide and regions
    section['direct_boundaries']=dict(trail=wide,regions=regions)
    for name in ['lantern-field']:
        args=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-'+name,'--target-dir',work/'cargo']
        log=run(*args,'--','--include-ignored',cwd=local)
        (work/(name+'.log')).write_text(log)
        counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
        assert counts
        section[name]=dict(passed=sum(int(x) for x,_ in counts),ignored=sum(int(y) for _,y in counts))
        announced=sum(map(int,re.findall(r'^running (\d+) tests?$',log,re.M)))
        assert announced and section[name]==dict(passed=announced,ignored=0)
        print(name,section[name],flush=True)
    from entrypoints import check_entries
    check_entries(run,root,game,work,section)
    attribution(run,root,game,local,work,section)
    bypass(run,local,work,section)

def rust_cases(run, game, work, reference):
    # Every test, including private seed modules, is its own driver.
    # Record the reference verdicts before installing the adapter.
    local=game if reference else work/'overlay/game'
    args=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-fx']
    if not reference: args+=['--target-dir',work/'cargo']
    log=run(*args,'--','--include-ignored',cwd=local)
    name='reference' if reference else 'fx'
    (work/(name+'.log')).write_text(log)
    rows=sorted(re.sub(r'\(line \d+\)','',s) for s in log.splitlines() if s.startswith('test ') and s.endswith(' ... ok'))
    print(name,len(rows),'passed',flush=True)
    count=sum(map(int,re.findall(r'test result: ok. (\d+) passed; 0 failed; 0 ignored',log)))
    announced=sum(map(int,re.findall(r'^running (\d+) tests?$',log,re.M)))
    assert announced and count==len(rows)==announced,(count,len(rows),announced)
    return rows

def generated_text(run,root,game,work,section):
    shutil.copy(game/'fx/src/minify.rs',work/'reference.rs')
    shutil.copy(root/'oracle/generated_text.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','generated_text.rs',
        '-C','link-arg=abi.o','-o','generated_text')
    count,short,bad,invalid=map(int,run('./generated_text').split())
    assert count>=1_000_000 and 0<short<count and 0<bad<count and 0<invalid<count
    section['generated_text']=dict(seed='5eed2026d15ca11e',per_entry=count,const_adapter_per_entry=count,runtime_adapter_per_entry=count,
                                   short_buffers=short,invalid_prefixes=bad,invalid_compact=invalid)
    print('generated text',section['generated_text'],flush=True)

def bypass(run,local,work,section):
    # Return neutral results from the generated runtime bindings. Keep the
    # actual constants, test sources and Rust declarations unchanged.
    originals={}
    counts={}
    try:
        for module in ('abi','store'):
            path=local/'fx/src'/(module+'.rs')
            src=originals[path]=path.read_text()
            pattern=r'(?m)^\s*pub fn (?:r#)?\w+\([^\n]*\) -> Result<(?:bool|u8|u32|i32|u64|i64|f32|f64), (?:LaserError|Error)> \{'
            def neutral(match):
                # A successful stage must advance the cursor. Skipping that
                # write while returning success makes its host loop forever.
                result='11' if 'pub fn fx_stage(' in match[0] else 'Default::default()'
                return match[0]+f' return Ok({result});'
            changed,n=re.subn(pattern,neutral,src)
            assert n>0
            counts[module]=n
            path.write_text('#![allow(unreachable_code,unused_variables)]\n'+changed)
        args=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-fx','--target-dir',work/'cargo']
        log=run(*args,'--','--include-ignored',cwd=local,reject=True)
        (work/'bypass.log').write_text(log)
        failed=re.findall(r'^test (.+) \.\.\. FAILED$',log,re.M)
        verdicts=re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log,re.M)
        assert failed and len(failed)==sum(int(n) for _,n,_ in verdicts),log[-1500:]
        assert all(int(i)==0 for _,_,i in verdicts)
        # Every reference case must yield an actual test verdict. An early
        # crash or a compile failure cannot satisfy the negative control.
        cases=sorted(re.sub(r'\(line \d+\)','',s).removesuffix('FAILED')+'ok' if s.endswith('FAILED')
                     else re.sub(r'\(line \d+\)','',s)
                     for s in log.splitlines() if s.startswith('test ') and s.endswith((' ... ok',' ... FAILED')))
        assert cases==section['cases'],set(cases)^set(section['cases'])
        assert 'law6_only_the_current_and_one_earlier_generation_survive' in failed
        section['bypass']=dict(bindings=counts,failed=sorted(failed),total=len(cases),binaries=len(verdicts))
        print('neutral runtime bindings rejected by',len(failed),'of',len(cases),'tests',flush=True)
    finally:
        for path,src in originals.items(): path.write_text(src)

def attribution(run,root,game,local,work,section):
    # Link the same K object with a counter on its public motion entry.
    # No source from this experiment remains in the normal test build.
    src=(work/'native/fx.c').read_text()
    tracked,n=re.subn(r'(?m)^uint32_t laser_fx_motion\([^\n;]*\) \{',
                      r'uint32_t fx_motion_entries;\n\g<0> ++fx_motion_entries;',src)
    assert n==1
    (work/'tracked.c').write_text(tracked)
    run('clang','-O3','-ffp-contract=off','-std=c11','-Inative','-c','tracked.c','-o','tracked.o')
    run('ar','rcs','libfxtrack.a','tracked.o','store.o')
    crate=local/'fx'
    build=crate/'build.rs'
    wrapper=crate/'src/definition.rs'
    original=wrapper.read_text()
    script=build.read_text()
    oracle=crate/'src/motion_reference.rs'
    example=crate/'examples/fx_attribution.rs'
    args=['cargo','run','--offline','--locked','-p','exact-game-fx','--target-dir',work/'cargo',
          '--example','fx_attribution','--',root/'oracle/vectors/motion.bin']
    try:
        shutil.copy(root/'oracle/attribution.rs',example)
        build.write_text(script.replace('fxk','fxtrack'))
        control=run(*args,cwd=local).split()
        assert control==['180','180'],control
        shutil.copy(game/'fx/src/definition.rs',oracle)
        changed,n=re.subn(r'crate::abi::fx_motion\(([^)]*)\)\.unwrap\(\)',
                          r'motion_reference::fx_motion(\1)',original)
        assert n==1
        wrapper.write_text('#[path="motion_reference.rs"] mod motion_reference;\n'+changed)
        fault=run(*args,cwd=local,reject=True).split()
        assert fault==['180','0'],fault
        section['motion_attribution']=dict(matched=int(control[0]),native_entries=int(control[1]),
                                            rust_matches=int(fault[0]),rust_entries=int(fault[1]))
        print('Rust fallback rejected',section['motion_attribution'],flush=True)
    finally:
        wrapper.write_text(original)
        build.write_text(script)
        oracle.unlink(missing_ok=True)
        example.unlink(missing_ok=True)
