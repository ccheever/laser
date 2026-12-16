"""All Android host effects are recorded in memory in this comparison."""
import json,shutil
from pathlib import Path

def install(oracle,target):
    text=target.read_text()
    a=text.index('fn build_android(')
    b=text.index('fn macos_build_refusal(',a)
    target.write_text(text[:a]+(oracle/'adapter/android.rs').read_text()+'\n'+text[b:])

def effects(text):
    text=text.replace('std::env::var_os(', 'host_root(').replace('std::fs::','fs::')
    text=text.replace('std::process::Command::new(', 'HostCommand::new(')
    text=text.replace('app.join("app.contract").is_file()', 'probe(&app.join("app.contract"))')
    text=text.replace('request.cwd.join(std::str::from_utf8(r.0).unwrap()).is_file()', 'probe(&request.cwd.join(std::str::from_utf8(r.0).unwrap()))')
    text=text.replace('builder.is_file()', 'probe(&builder)').replace('env!("CARGO_MANIFEST_DIR")','"tree/cli"')
    assert all(b not in text for b in ['std::process','std::env','std::fs','.is_file()'])
    return text.replace('fn build_android(', 'pub(super) fn build_android(')

def compare(run,oracle,w,capture=False):
    source=(run.tree/'cli/src/ops/release.rs').read_text()
    body=source[source.index('fn build_android('):source.index('fn publish_web(')]
    (w/'stock_android.rs').write_text(effects(body))
    adapter=effects((oracle/'adapter/android.rs').read_text())
    before='        let mut r = Reader(&buf[..n]);'
    assert adapter.count(before)==1
    typed=adapter.replace(before,'        capture(&state, &facts, raw.unwrap_or_default(), dest.unwrap_or_default(), &mode, &path, &detail, &bytes, profile.permits_native_code_ota(), &buf[..n]);\n'+before)
    (w/'typed_android.rs').write_text(typed.replace('assert!(k::xcli_android_reply','record_reply(reply);\n        assert!(k::xcli_android_reply'))
    reader=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'reader.rs').write_text(reader[reader.index('pub(crate) struct Reader'):reader.index('    fn fix(')]+'}\n')
    shutil.copy(oracle/'android_cases.rs',w)
    run.link(w/'android_cases.rs','android_cases','-L','.','-lstatic=manual',crates=('exact_toolchain','exact_toolchain_api'))
    answers=run.run(w/'android_cases')
    if capture:(oracle/'android.jsonl').write_text(answers)
    assert (oracle/'android.jsonl').read_bytes()==answers.encode()
    cases=[json.loads(line) for line in answers.encode().splitlines()]
    assert {row[0] for case in cases for row in case[-1]}==set(range(1,21))
    run.report['android_cases']=dict(cases=len(cases),steps=sum(len(case[-1]) for case in cases))
    print('Android staging',run.report['android_cases'],flush=True)

def controls(run,oracle,w):
    import os
    # A provider answer for the other profile is valid. The copy that
    # omits the entry starts from the same control state as the copy
    # substituting a reply. Compare only public answers and host traces.
    text=effects((oracle/'adapter/android.rs').read_text())
    first=text.index('    let mut state = k::xcli_android_begin(')
    last=text.index('    let mode = ',first)
    init=text[first:last].split(' = ',1)[1].rstrip().rstrip(';')
    control='''    let fault=std::env::var("XCLI_ANDROID_FAULT").unwrap_or_default();
    let mut state = if fault=="skip" {
        k::XcliAndroidStaging::default()
    } else {
        '''+init+'''
    };
    if !fault.is_empty() {
        state = k::XcliAndroidStaging {step: 1, direct: false, ..Default::default()};
    }
'''
    (w/'typed_android.rs').write_text(text[:first]+control+text[last:])
    source=(oracle/'android_cases.rs').read_text()
    first=source.index('        assert_eq!(effects,LOG.take()')
    last=source.index('    if time.is_some()',first)
    source=source[:first]+'''        let public=match(original,actual) {
            (Ok(a),Ok(b))=>(&a.result,&a.text,&a.artifacts)==(&b.result,&b.text,&b.artifacts),
            (Err(a),Err(b))=>a==b,
            _=>false
        };
        println!("{} {}",public as u32,(effects==LOG.take()) as u32);
    }
'''+source[last:]
    (w/'android_controls.rs').write_text(source)
    run.link(w/'android_controls.rs','android_controls','-L','.','-lstatic=manual')
    result={}
    for fault in ('','skip','replace'):
        old=os.environ.get('XCLI_ANDROID_FAULT')
        os.environ['XCLI_ANDROID_FAULT']=fault
        try:
            answers=run.run(w/'android_controls').splitlines()
        finally:
            if old is None: del os.environ['XCLI_ANDROID_FAULT']
            else: os.environ['XCLI_ANDROID_FAULT']=old
        assert len(answers)==192
        counts=dict(answers=sum(s[0]=='0' for s in answers),effects=sum(s[-1]=='0' for s in answers))
        if fault:
            assert min(counts.values())>0
            result[fault]=counts
        else: assert set(answers)=={'1 1'}
    run.report['android_controls']=result
    print('Android controls',result,flush=True)
