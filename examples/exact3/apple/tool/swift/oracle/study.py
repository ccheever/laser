"""Compile a second, test-only surface beside the original private functions."""
from pathlib import Path
import os,re,shutil,subprocess
from adapter.install import closing,base
from harvest import reset
from interface import shared

def alias(src,name,body):
    match=re.search(r'^( *)(?:pub(?:\(\w+\))? )?fn '+name+r'\(',src,re.M)
    assert match,name
    left=src.index('{',match.end())
    right=closing(src,left)
    sig=src[match.start():left].strip().replace('fn '+name+'(', 'fn probe_'+name+'(')
    fn=sig+'{\n if k::skipping(){'+src[left+1:right]+'\n }else{\n'+body+'\n }\n}\n'
    if '&self' in sig or '&mut self' in sig: fn='impl SwiftHooks {\n'+fn+'}\n'
    return fn

def observe(binding):
    def instrument(m):
        fn,s=m[1],m[0]
        if 'dst: &mut [u8]' in s:
            corrupt='if out_ret>0 { let end=out_ret as u32 as usize; dst[end-1]^=1; }'
            if fn=='at_swift_row_job':corrupt='if out_ret>1 {dst[0]^=1;}'
            if fn=='at_swift_plan':corrupt='if out_ret>0 {dst[0]^=1;}'
            if fn=='at_sdui_attach':corrupt='if out_ret>0 {let mut p=0;while p<out_ret as usize {p+=4+u32::from_le_bytes(dst[p..p+4].try_into().unwrap()) as usize;dst[p-1]^=1;}}'
        elif 'Result<u32,' in s:corrupt='if out_ret<2 {out_ret^=1;}'
        else:return s
        return s.replace('LaserError::from_status(st)?;', 'LaserError::from_status(st)?; if super::observed("'+fn+'"){'+corrupt+'}')
    return re.sub(r'(?m)^pub fn (at_\w+)\([^\n]*\{[\s\S]*?^\}',instrument,binding)

def exercise(tree,copy,tool,work,run,total):
    reset(tree,tool)
    root=tool/'src/build'
    lib=tool/'src/lib.rs'
    assert not (tool/'build.rs').exists()
    helpers=['swift_k.rs','swift.rs','generate.rs','raster.in','sdui.in']
    try:
        for name in ('raster.in','sdui.in'):
            raw=(tool/'examples'/name).read_text()
            raw=raw.replace('std::env::var_os(', 'super::env_reply(').replace('std::fs::read_to_string(', 'super::manifest_reply(')
            raw=raw.replace('use std::process::Command;', 'use super::MockCommand as Command;')
            (tool/'src'/name).write_text(raw)
        (tool/'src/swift.rs').write_text(observe((work/'abi/swift.rs').read_text()))
        (tool/'src/swift_k.rs').write_text((base/'io.rs').read_text()+'\n'+Path('oracle/observe.rs').read_text())
        (tool/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("SWIFT_LIB").unwrap());println!("cargo:rustc-link-lib=static=swiftk");}')
        lib.write_text(lib.read_text()+'\nmod swift_k;\n')
        entries=[]
        for module,tag in [('swift_hooks','swift'),('row_raster','row'),('sdui','sdui')]:
            file=root/(module+'.rs')
            src=file.read_text()
            code='\nuse crate::swift_k as k;\n'
            cases=Path('oracle/'+tag+'.probe').read_text()
            for part in (base/(tag+'.in')).read_text().strip('\n').split('\n\n'):
                name,body=part.split('\n',1)
                assert 'test("'+name+'"' in cases,name
                entries.append(name)
                code+=alias(src,name,body)
            if tag=='swift':
                code+=shared(root,False)+'\n'+(base/'emit.rs').read_text()
                code+='\n#[cfg(test)] mod generated {include!("../generate.rs");}\n'
            if tag=='sdui':code+='\n'+(base/'command.rs').read_text()
            file.write_text(src+'\n'+code+'\n'+cases)
        (tool/'src/generate.rs').write_text(Path('oracle/generate.rs').read_text())
        shutil.copyfile('oracle/process.rs',work/'process.rs')
        (work/'mock').mkdir(exist_ok=True)
        run('rustc','--edition=2021','process.rs','-o','mock/cargo')
        cmd=['cargo','test','--locked','--offline','--config','profile.test.package.exact-apple-tool.opt-level=1',
             '-p','exact-apple-tool','--lib','--','swift_study_','--nocapture','--test-threads=1']
        env=dict(os.environ,SWIFT_LIB=str(work),SWIFT_N=str(total),SWIFT_MOCK=str(work/'mock'))
        print(' '.join(cmd),flush=True)
        log=work/'study.log'
        with log.open('w') as f:
            p=subprocess.run(cmd,cwd=copy,env=env,stdout=f,stderr=subprocess.STDOUT)
        text=log.read_text()
        if p.returncode:
            print('\n'.join([line[:240] for line in text.splitlines() if 'error' in line or 'panicked' in line])[:1800],text[-1500:])
            raise RuntimeError('see study.log')
        seen=re.findall(r'R9 (\w+) refused',text)
        generated={k:int(n) for k,n in re.findall(r'R11 (\w+) (\d+)',text)}
        assert sorted(seen)==sorted(entries),(seen,entries)
        expected=set(re.findall(r'check!\(\s*(\w+),',Path('oracle/generate.rs').read_text()))|{'emit','emit_host_hooks'}
        assert set(generated)==expected and min(generated.values())>=total,generated
        return dict(command=' '.join(cmd),entries=sorted(entries),bypass_refused=len(seen),
                    discarded_refused=len(seen),generated=generated)
    finally:
        (tool/'build.rs').unlink(missing_ok=True)
        for name in helpers:(tool/'src'/name).unlink(missing_ok=True)
        reset(tree,tool)

def overflow(tree,work,run):
    def function(src,name):
        pos=src.index('pub(super) fn '+name+'(')
        left=src.index('{',pos)
        return src[pos:left+1],src[left+1:closing(src,left)]+'}'
    root=tree/'apple/tool/src/build'
    split=''.join(function((root/'window_hooks.rs').read_text(),'route_split_specs'))
    sig,body=function((root/'swift_hooks.rs').read_text(),'configure_window_hosts')
    probe=(base/'swift.in').read_text().split('configure_window_hosts\n')[1].split('\n\n')[0]
    src=Path('oracle/overflow.rs').read_text().replace('/* split */',split).replace('/* original */',sig+body)
    src=src.replace('/* adapter */',sig.replace('fn configure','fn probe_configure')+probe+'\n}')
    (work/'overflow.rs').write_text(src)
    (work/'overflow_io.rs').write_text((base/'io.rs').read_text().replace('include!("swift.rs")','include!("abi/swift.rs")').replace('#![allow(dead_code,unused_imports)]',''))
    counts={}
    for checks,debug in [('yes','no'),('no','yes')]:
        run('rustc','--edition=2021','-Awarnings','-C','debug-assertions='+debug,'-C','overflow-checks='+checks,'-L','.','-lstatic=swiftk','overflow.rs')
        counts[checks]=int(run('./overflow',checks))
    return counts
