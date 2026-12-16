from pathlib import Path
import re
from numerics import routed_motion

def run_tests(run,cargo,rust,work,env,harvest):
    libs=[]
    deps=[]
    import json
    for row in map(json.loads,cargo('build','--message-format=json').splitlines()):
        for name in row.get('filenames',[]):
            if name.endswith('.rlib'):
                libs.extend(['-L',str(Path(name).parent)])
                crate=row['target']['name']
                if crate in ('libm','exact_color','exact_num'):
                    deps.extend(['--extern',crate+'='+name])
                if crate=='exact_motion':
                    motion=name
    if harvest is True:
        # The same two libm substitutions as the rotation comparison.
        src=routed_motion(work,rust)
        motion=str(src/'libexact_motion.rlib')
        run('rustc','--edition=2021','--crate-name=exact_motion','--crate-type=rlib',
            src/'lib.rs',*libs,*deps,'-o',motion)
        libs.extend(['-Ldependency='+str(src)])
    libs.extend(['--extern','exact_motion='+motion])
    path=rust/'web/motion/src'
    target=work/('trace' if harvest else 'adapter')
    if harvest=='platform': target=work/'platform-trace'
    if harvest:
        # Keep every reference body intact. Expose read access for private test queries.
        (work/'probe.rs').write_text((path/'lib.rs').read_text()+'\nimpl Motion { pub fn probe(&self)->&Engine {&self.engine} }\n')
        (work/'codec.rs').write_bytes((path/'codec.rs').read_bytes())
        run('rustc','--edition=2021','--crate-type=rlib',work/'probe.rs',*libs,'-o',work/'libprobe.rlib')
        libs.extend(['--extern','probe='+str(work/'libprobe.rlib'),'--cfg','harvest'])
    else:
        libs.extend(['-L',work,'-lstatic=wm'])
    run('rustc','--test','--edition=2021','oracle/adapter/lib.rs',*libs,'-o',target,
        env=dict(env,BINDINGS=str(work/'webmotion.rs'),TESTS=str(path/'tests.rs')))
    log=run(target,'--test-threads=1','--nocapture')
    (work/(target.name+'.log')).write_text(log)
    print(log[-260:])
    passed=test_count(log)
    extra=len(re.findall(r'^test zz_\w+ \.\.\.',log,re.M))
    rows=[r for s,r in sorted(re.findall('TRACE ([0-9]+) (.*)',log),key=lambda x:int(x[0]))]
    return rows,passed-extra,extra,libs


def test_count(log):
    reports=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    assert reports and all(int(f)==int(i)==0 for _,f,i in reports),log[-900:]
    count=sum(int(n) for n,_,_ in reports)
    assert count>0
    return count


def bypass(run,libs,rust,work,env):
    # Intercept the generated native bindings below the adapter. A pure
    # Rust implementation never reaches these stubs, so its tests would
    # still pass and invalidate the control.
    import shutil
    root=work/'native_control'
    root.mkdir(exist_ok=True)
    symbols=re.findall(r'@export_abi\s+fn (wm_\w+)\(',Path('codec.lsrk').read_text())
    assert symbols
    bindings=(work/'webmotion.rs').read_text()
    for symbol in symbols+['wm_call']:
        call='    let st = unsafe { laser_'+symbol+'('
        assert bindings.count(call)==1,symbol
        group='session' if symbol=='wm_call' else 'codec'
        answer='Err(LaserError::Fail(1))' if group=='session' else 'Ok(Default::default())'
        stub=('    if let Ok(skip) = std::env::var("WM_SKIP") {\n'
              '        if skip == "'+symbol+'" || skip == "'+group+'" { return '+answer+'; }\n'
              '    }\n')
        bindings=bindings.replace(call,stub+call)
    start=bindings.index('pub fn wm_call(')
    point=bindings.index('    Ok(out_ret)',start)
    record="""    if out_ret != 0 && out_ret < u32::MAX - 1 {
        crate::COMPLETED.with(|v| v.borrow_mut().push(a[0]));
    }
"""
    bindings=bindings[:point]+record+bindings[point:]
    (root/'bindings.rs').write_text(bindings+Path('oracle/methods.rs').read_text())
    def build(src,name):
        target=root/name
        run('rustc','--test','--edition=2021',src,*libs,'-o',target,
            env=dict(env,BINDINGS=str(root/'bindings.rs'),TESTS=str(rust/'web/motion/src/tests.rs')))
        return target
    target=build('oracle/adapter/lib.rs','control')
    tests=run(target,'--test-threads=1','--nocapture',env=dict(env,WM_SKIP=''))
    reference=(rust/'web/motion/src/lib.rs').read_text()
    expected=set(re.findall(r'^    pub fn (\w+)\(',reference,re.M)) | {'default'}
    methods=dict(re.findall(r'completed (\w+) (\d+)',tests))
    assert set(methods)==expected,(methods,expected)
    print('Observed K operations for',len(methods),'methods',flush=True)
    passed=test_count(tests)
    rejected={}
    for name in ['session','codec']+symbols:
        filters=['tests::'] if name in ['session','codec'] else []
        result=run(target,'--test-threads=1',*filters,env=dict(env,WM_SKIP=name),reject=True)
        (root/(name+'.log')).write_text(result)
        match=re.search(r'test result: FAILED\. \d+ passed; (\d+) failed',result)
        assert match and int(match[1])>0,result[-900:]
        rejected[name]=int(match[1])

    # Recreate the reviewers' substitution. The same disabled native
    # bindings must leave every test green with the original Rust codec.
    shutil.copytree('oracle/adapter',root/'adapter',dirs_exist_ok=True)
    shutil.copyfile('oracle/programs.rs',root/'programs.rs')
    shutil.copyfile(rust/'web/motion/src/codec.rs',root/'adapter/codec.rs')
    pure=build(root/'adapter/lib.rs','rust_codec')
    control=run(pure,'--test-threads=1',env=dict(env,WM_SKIP='codec'))
    assert test_count(control)==passed
    print('Rust codec is independent of disabled bindings. K failures',rejected,flush=True)
    # Recreate Q1 with the two original pan bodies. The ordinary suite
    # must pass, then the operation receipt must catch the missing K call.
    shutil.copytree('oracle/adapter',root/'pan',dirs_exist_ok=True)
    file=root/'pan/lib.rs'
    code=file.read_text()
    code=code.replace('pub struct Motion {','pub struct Motion {\n    pan: Option<(u32,exact_motion::VelocityTracker)>,')
    code=code.replace('let m = Self {','let m = Self { pan: None,')
    for method in ('pan_sample','pan_release'):
        expr=r'    pub fn '+method+r'\(.*?\n    }'
        body=re.search(expr,reference,re.S)[0].replace('VelocityTracker::new()', 'exact_motion::VelocityTracker::new()')
        code,count=re.subn(expr,lambda _:body,code,flags=re.S)
        assert count==1
    file.write_text(code)
    pan=build(file,'rust_pan')
    normal=run(pan,'--test-threads=1','--skip','wm_methods',env=dict(env,WM_SKIP=''))
    assert test_count(normal)==passed-1
    failure=run(pan,'--exact','wm_methods',env=dict(env,WM_SKIP=''),reject=True)
    assert 'missing or wrong K operation for pan_sample' in failure,failure
    print('Original Rust pan bodies passed ordinary tests and failed the K operation check',flush=True)
    return rejected,{key:int(value) for key,value in methods.items()}


def trace(rows):
    import struct
    v=bytearray()
    for line in rows:
        meta,words=line.split('|')
        n,m,t=meta.split(' ')
        data=bytes.fromhex(t)
        v.extend(struct.pack('<III',int(n),int(m),len(data)))
        v.extend(data)
        values=[int(s,16) for s in words.split()]
        assert len(values)==int(n)+int(m)
        v.extend(struct.pack('<'+'Q'*len(values),*values))
    return 'const WM_TRACE: Slice[u8]=b"'+''.join(chr(92)+'x%02x'%x for x in v)+'"\n'+Path('oracle/replay.lsrk').read_text()

def abi_test(rows):
    import struct,json
    data=bytearray()
    for line in rows:
        t,words,ret,reply=json.loads(line)
        text=bytes.fromhex(t)
        data.extend(struct.pack('<IIQ',len(text),len(words)-17,int(ret,16)%(1<<64)))
        for x in words: data.extend(struct.pack('<Q',int(x,16)))
        data.extend(text)
        for x in reply: data.extend(struct.pack('<Q',int(x,16)))
    return 'const WM_ABI: Slice[u8]=b"'+''.join(chr(92)+'x%02x'%x for x in data)+'"\n'+Path('oracle/abi.lsrk').read_text()
