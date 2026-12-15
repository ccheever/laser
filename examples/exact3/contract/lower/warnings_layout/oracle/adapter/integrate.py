from collections import Counter
from pathlib import Path
import os,json,re,shutil,subprocess,hashlib
here=Path(__file__).resolve().parent

def link(work,ref,src,w,forward=True):
    ffi=src.parent/'wl_ffi'
    ffi.mkdir()
    # A cached build script can still watch a different checkout's archive.
    # Give each implementation and generated ABI a distinct Cargo identity.
    digest=hashlib.sha256((work/'liblayout.a').read_bytes()+(work/'abi/layout.rs').read_bytes()).hexdigest()
    version='0.1.0-k'+digest
    (ffi/'Cargo.toml').write_text(f'[package]\nname="wl-ffi"\nversion="{version}"\nedition="2024"\n[lib]\npath="layout.rs"\n')
    (ffi/'build.rs').write_text('// '+digest+'\n'+'''fn main(){
        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rerun-if-env-changed=WL_LIB");
        println!("cargo:rustc-link-search=native={}",std::env::var("WL_LIB").unwrap());
        println!("cargo:rustc-link-lib=static=layout");
        println!("cargo:rerun-if-changed={}/liblayout.a",std::env::var("WL_LIB").unwrap());
    }''')
    shutil.copyfile(work/'abi/layout.rs',ffi/'layout.rs')
    with (src.parent/'Cargo.toml').open('a') as f:f.write('\n[dependencies.wl-ffi]\npath="wl_ffi"\n')
    lock=ref/'Cargo.lock'
    s=lock.read_text()
    i=s.index('dependencies = [',s.index('name = "contract-lower"'))+len('dependencies = [')
    lock.write_text(s[:i]+'\n "wl-ffi",'+s[i:]+'\n[[package]]\nname = "wl-ffi"\nversion = "'+version+'"\n')
    if forward:
        shutil.copyfile(here/'forward.rs',w/'forward.rs')
        with (src/'warnings.rs').open('a') as f:f.write('\nmod forward;\n')
    os.environ.update(WL_LIB=str(work),WL_INPUT=str(here.parent/'vectors.tsv'),RUST_TEST_THREADS='2')

def replace(src,w):
    threshold=re.search(r'const CL_WL_IMPLAUSIBLE: f64=([0-9.]+)',(here.parents[1]/'line_height.lsrk').read_text())[1]
    modules=dict(line_height=['multiplier'],geometry=['unnamed'],fixed_beside=['fixed_beside'],
                 width=['last','rows','text_px_width'],transform=['owners'],transform_drag=['check'],rows=['row_lookup'])
    for name in list(modules)+['own_list','scroll_bound','container']:
        orig=(w/(name+'.rs')).read_text()
        assert '#[test]' not in orig
        text=''.join('pub(super) use super::forward::'+item+';\n' for item in modules.get(name,[]))
        if name=='line_height':text+='pub(crate) const IMPLAUSIBLE:f64='+threshold+';\n'
        if name=='width':text+='pub(crate) use super::forward::horizontal_flex;\n'
        for module,item,op in [('width','width_padding',2),('container','flex_on_block',3),('scroll_bound','scroll_grows',4)]:
            if name==module:
                text+='pub(super) fn '+item+'(v:&[super::Node],s:&[super::StyleDecl],o:&mut Vec<super::LowerError>){super::forward::view('+str(op)+',v,s,o)}\n'
        (w/(name+'.rs')).write_text(text)

def cli(work,ref,tag,cmd):
    # The pinned Runner can reject a computed style before the assertion
    # expecting style.overflow_x. Compare the actual unmodified test runs.
    p=subprocess.run(cmd,cwd=ref,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(tag+'.log')).write_text(p.stdout)
    tests=dict(re.findall(r'^test ((?:fixed_beside|transform_binding)::\w+) \.\.\. (ok|FAILED)$',p.stdout,re.M))
    summary=re.search(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',p.stdout)
    assert summary and tests,p.stdout[-1200:]
    passed,failed,ignored=map(int,summary.groups()[1:])
    assert passed==list(tests.values()).count('ok') and failed==list(tests.values()).count('FAILED')
    assert all(any(name.startswith(module+'::') and state=='ok' for name,state in tests.items())
               for module in ('fixed_beside','transform_binding'))
    failures={}
    if failed:
        case='transform_binding::dynamic_transform_values_are_not_rejected_from_their_initial_values'
        reason='implement missing format-7 constructs: {"style-binding.computed": 1}'
        assert p.returncode==101 and failed==1 and tests.get(case)=='FAILED',p.stdout[-1200:]
        assert 'transform_binding.rs:630:9:\n'+reason+'\n' in p.stdout,p.stdout[-1200:]
        failures[case]=reason
    else:
        assert p.returncode==0
    return tests,dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored,failures=failures)

def test(work,run,stage):
    cargo=['cargo','test','--offline','--locked','-p']
    command=cargo+['contract','--test','it','--','fixed_beside::','transform_binding::']
    os.environ['RUST_TEST_THREADS']='2'
    baseline,original=cli(work,stage(pristine=True),'contract-original',command)
    print('contract-original',original,flush=True)
    ref,src,w=stage()
    link(work,ref,src,w)
    replace(src,w)
    # Reuse the same input constructors on the integrated Rust interface.
    shutil.copyfile(here.parent/'harvest.rs',w/'harvest.rs')
    inputs=re.findall(r'edit\("([0-9.]+)"\)',(src/'edits.rs').read_text())
    assert inputs
    (w/'edits_cases.rs').write_text(json.dumps(inputs))
    with (src/'warnings.rs').open('a') as f:f.write('\n#[cfg(test)] mod harvest;\n')
    results={'contract-original':original}
    for name in ['contract-lower','exact-core-eval','contract']:
        trace=work/(name+'.trace')
        trace.unlink(missing_ok=True)
        os.environ['WL_TRACE']=str(trace)
        cmd=cargo+[name]
        if name=='contract-lower':cmd+=['--','--skip','warnings::forward::layout_abi','--skip','warnings::harvest::']
        if name=='contract':
            observed,results[name]=cli(work,ref,name,command)
            assert observed==baseline and results[name]==original,(observed,baseline)
            assert {5,11,12,16}<=set(trace.read_bytes())
            results[name]['by_op']=dict(sorted(Counter(trace.read_bytes()).items()))
        else:
            log=run(cmd,name,ref)
            counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
            passed,failed,ignored=[sum(map(int,col)) for col in zip(*counts)]
            assert passed and not failed
            results[name]=dict(command=' '.join(cmd),passed=passed,failed=failed,ignored=ignored)
        assert trace.stat().st_size>0
        results[name].update(calls=trace.stat().st_size,ops=sorted(set(trace.read_bytes())))
        print(name,results[name],flush=True)
    del os.environ['WL_TRACE']
    cmd=cargo+['contract-lower','--lib','--no-run','--message-format=json']
    artifacts=run(cmd,'artifacts',ref)
    binary,=[item['executable'] for item in (json.loads(l) for l in artifacts.splitlines() if l.startswith('{')) if item.get('executable') and item['target']['name']=='contract_lower']
    extra=work/'extra.tsv'
    extra.unlink(missing_ok=True)
    trace=work/'extra.trace'
    trace.unlink(missing_ok=True)
    os.environ.update(WL_CAPTURE=str(extra),WL_TRACE=str(trace))
    added=run([binary,'warnings::harvest::'],'supplement',ref)
    del os.environ['WL_TRACE']
    passed=int(re.search(r'test result: ok\. (\d+) passed',added)[1])
    assert passed>0
    lines=extra.read_text().splitlines()
    ref_cases=set((here.parent/'vectors.tsv').read_text().splitlines())
    assert set(lines)<=ref_cases
    ops=sorted(set(int(row.split('\t')[0]) for row in lines))
    calls=Counter(trace.read_bytes())
    assert calls==Counter(int(row.split('\t')[0]) for row in lines)
    results['supplement']=dict(command='warnings::harvest::',passed=passed,calls=len(lines),ops=ops,by_op=dict(sorted(calls.items())))
    test=[binary,'--exact','warnings::forward::layout_abi']
    checked=run(test,'adapter',ref)
    assert int(re.search(r'test result: ok\. (\d+) passed',checked)[1])>0
    ops=sorted(set(int(line.split('\t')[0]) for line in (here.parent/'vectors.tsv').read_text().splitlines()))
    assert ops==results['supplement']['ops']
    for op in ops:
        p=subprocess.run(test,cwd=ref,env=dict(os.environ,WL_BYPASS=str(op)),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/f'bypass{op}.log').write_text(p.stdout)
        assert p.returncode and 'assertion ' in p.stdout and '1 failed' in p.stdout,op
    results['abi']=dict(command=' '.join(cmd)+' then --exact warnings::forward::layout_abi',bypass_refused=ops)
    (work/'integration.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
