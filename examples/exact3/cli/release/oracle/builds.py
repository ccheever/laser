import os,shutil,re

def install(oracle,target):
    source=target.read_text()
    a=source.index('fn has_macos_sdk(')
    b=source.index('fn detect_host_env(',a)
    begin=source.index('fn build_ios(',b)
    end=source.index('fn sign_bundle(',begin)
    source=source[:begin]+(oracle/'adapter/ios.rs').read_text()+'\n'+source[end:]
    begin=source.index('fn build_macos(',b)
    end=source.index('/// Validate a profile',begin)
    source=source[:begin]+(oracle/'adapter/macos.rs').read_text()+'\n'+source[end:]
    c=source.index('fn profile_refusal(',b)
    e=source.index('fn build_android(',c)
    f=source.index('fn publish_web(',e)
    g=source.index('fn macos_build_refusal(',f)
    target.write_text(source[:a]+(oracle/'adapter/build_probes.rs').read_text()+'\n'+source[b:c]+
        (oracle/'adapter/build.rs').read_text()+'\n'+source[e:f]+source[g:])

def compare(run,oracle,w,capture=False):
    src=run.tree/'cli/src/ops/release.rs'
    s=src.read_text()
    original=(s[s.index('fn host_unavailable('):s.index('/// '+chr(96)+'exact setup')]+
        s[s.index('fn profile_refusal('):s.index('fn build_android(')]+
        s[s.index('fn build_web('):s.index('fn macos_build_refusal(')])
    (w/'original_build.rs').write_text(original.replace('pub fn build(', 'pub fn stock('))
    shutil.copy(oracle/'adapter/build.rs',w)
    shutil.copy(oracle/'build_cases.rs',w)
    run.link(w/'build_cases.rs','build_cases','-L','.','-lstatic=manual',crates=('exact_toolchain_api','exact_static_web','tempfile'))
    result=run.run(w/'build_cases')
    if capture:(oracle/'build.jsonl').write_text(result)
    assert (oracle/'build.jsonl').read_bytes()==result.encode()
    run.report['build_cases']=result.count('\n')
    print('Build',run.report['build_cases'],flush=True)
    count,accepted=map(int,run.run(w/'build_cases','generated').split())
    assert count==1000000 and 0<accepted<count
    run.report['build_generated']={'cases':count,'accepted':accepted}
    print('Generated builds',run.report['build_generated'],flush=True)

def probes(run,oracle,w):
    src=run.tree/'cli/src/ops/release.rs'
    s=src.read_text()
    original=s[s.index('fn has_macos_sdk('):s.index('fn detect_host_env(')]+s[s.index('fn publish_web('):s.index('fn build_web(')]
    tests=(src.with_suffix('')/'tests.rs').read_text()
    names=re.findall(r'#\[test\]\s*fn (\w+)\(\)',tests)
    assert len(names)==2 and tests.count('#[test]')==2
    calls=''.join(name+'();' for name in names)
    (w/'tests.rs').write_text(tests.replace('#[test]','')+'\npub fn run(){'+calls+'}\n')
    previous=os.environ.get('CARGO_MANIFEST_DIR')
    try:
        os.environ['CARGO_MANIFEST_DIR']=str(run.tree/'cli')
        for name,body in [('stockprobes',original),('kprobes',(oracle/'adapter/build_probes.rs').read_text())]:
            p=w/'probe_tests.rs'
            p.write_text('use std::path::Path;\nmod k{include!(env!("XCLI_BINDINGS"));}\n'+body+'\nmod tests;\nfn main(){tests::run();println!("2")}\n')
            run.link(p,name,'-L','.','-lstatic=manual',crates=('exact_static_web','tempfile'))
            output=run.run(w/name)
            assert output.strip()=='2'
            run.report[name]=2
            print(name,2,flush=True)
    finally:
        if previous is None:os.environ.pop('CARGO_MANIFEST_DIR',None)
        else:os.environ['CARGO_MANIFEST_DIR']=previous
