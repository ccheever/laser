"""Use the original functions with deterministic completions for host effects."""
import json,re,shutil

def install(oracle,target):
    s=target.read_text()
    a=s.index('fn load_host_metadata_for_plan(')
    b=s.index('fn check_source_fix(',a)
    target.write_text(s[:a]+(oracle/'adapter/host_pack.rs').read_text()+'\n'+s[b:])

def effects(s):
    s=s.replace('std::env::var_os("EXACT_TOOLCHAIN_ROOT")','toolchain_root()')
    s=s.replace('HostPackManifest::load_metadata_only','load_metadata')
    s=re.sub(r'(embedded|cached|file)\.is_file\(\)',r'probe(&\1)',s)
    assert '.is_file()' not in s and 'std::env::' not in s
    return s.replace('fn load_host_metadata_for_plan(', 'pub(super) fn load_host_metadata_for_plan(').replace('fn resolve_host_pack_for_stamp(', 'pub(super) fn resolve_host_pack_for_stamp(')

def compare(run,oracle,w,capture=False):
    src=(run.tree/'cli/src/ops/release.rs').read_text()
    body=src[src.index('fn load_host_metadata_for_plan('):src.index('fn check_source_fix(')]
    (w/'stock_host.rs').write_text(effects(body))
    adapted=effects((oracle/'adapter/host_pack.rs').read_text())
    anchor='let mut reply = 1;'
    assert adapted.count(anchor)==1
    (w/'typed_host.rs').write_text(adapted.replace(anchor,
        'record(&answers,fetched,&words,text);\n        '+anchor))
    shutil.copy(oracle/'host_cases.rs',w)
    run.link(w/'host_cases.rs','host_cases','-L','.','-lstatic=manual',crates=('exact_toolchain_api','exact_apple_stamp'))
    result=run.run(w/'host_cases')
    if capture:(oracle/'host.jsonl').write_text(result)
    assert (oracle/'host.jsonl').read_bytes()==result.encode()
    rows=list(map(json.loads,result.splitlines()))
    assert {step[2][0] for row in rows for step in row[-1]}==set(range(1,19))
    run.report['host_selection']={'cases':len(rows),'steps':sum(len(row[-1]) for row in rows)}
    print('Host pack',run.report['host_selection'],flush=True)

def controls(run,oracle,w):
    """Inject faults only into a private second copy of the working adapter."""
    import os
    body=(w/'typed_host.rs').read_text()
    main=(w/'host_cases.rs').read_text()
    before='let n = k::xcli_host_pack('
    after='let text = std::str::from_utf8('
    assert body.count(before)==body.count(after)==1
    changed=body.replace(before,'''if std::env::var("XCLI_HOST_FAULT").as_deref()==Ok("skip") {
            return Err(String::from("skipped selection"));
        }
        '''+before).replace(after,'''if std::env::var("XCLI_HOST_FAULT").as_deref()==Ok("replace") {
            words[0]=16;
        }
        '''+after)
    (w/'host_variant.rs').write_text(changed)
    main=main.replace('"typed_host.rs"','"host_variant.rs"')
    compare='assert_eq!(stock, typed, "{bits} {sdk:?}");'
    assert main.count(compare)==2
    main=main.replace(compare,'let matched=stock==typed;')
    main=main.replace('(json!(stock), actions)','(matched, actions)')
    main=re.sub(r'\(json!\(stock\.map\([^\n]+', '(matched, actions)',main)
    main=main[:main.index('        assert_eq!(actions, trace()')]+'''        let same=actions==trace();
        println!("{} {}",answer as u8, same as u8);
    }
}
'''
    (w/'host_control.rs').write_text(main)
    run.link(w/'host_control.rs','host_control','-L','.','-lstatic=manual')
    reference=run.run(w/'host_control').splitlines()
    assert len(reference)==128 and set(reference)=={'1 1'}
    faults={}
    for name in ['skip','replace']:
        os.environ['XCLI_HOST_FAULT']=name
        try: values=run.run(w/'host_control').splitlines()
        finally: del os.environ['XCLI_HOST_FAULT']
        assert len(values)==len(reference)
        faults[name]=dict(answers=sum(s[0]=='0' for s in values),effects=sum(s[-1]=='0' for s in values))
        assert min(faults[name].values())>0
    run.report['host_controls']=faults
    print('Host controls',faults,flush=True)
