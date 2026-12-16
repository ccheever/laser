import shutil

def compare(run,oracle,w,capture=False):
    s=(run.tree/'cli/src/ops/release.rs').read_text()
    a=s.index('let diagnostic = String::from_utf8_lossy(&built.stderr);')
    b=s.index('        return Err(format!(',a)
    start=s.index('lines.into_iter().rev()',b)
    end=s.index('\n',start)
    stock='fn original(raw:&[u8])->String{\n'+s[a:b].replace('&built.stderr','raw')+s[start:end]+'\n}\n'
    (w/'original_tail.rs').write_text(stock)
    adapter=(oracle/'adapter/android.rs').read_text()
    (w/'typed_tail.rs').write_text(adapter[adapter.index('fn android_tail('):])
    shutil.copy(oracle/'stderr_cases.rs',w)
    run.link(w/'stderr_cases.rs','stderr_cases','-L','.','-lstatic=manual')
    result=run.run(w/'stderr_cases')
    if capture:(oracle/'stderr.jsonl').write_text(result)
    assert result.encode()==(oracle/'stderr.jsonl').read_bytes()
    cases=result.count('\n')
    print('Builder output',cases,flush=True)
    count,invalid=map(int,run.run(w/'stderr_cases','generated').split())
    assert count==1000000 and 0<invalid<count
    run.report['builder_stderr']=dict(cases=cases,generated=count,invalid=invalid)
    print('Builder bytes',run.report['builder_stderr'],flush=True)

def controls(run,oracle,w):
    src=(oracle/'stderr_cases.rs').read_text()
    src=src[:src.index('    for raw in &cases{\n        let t=')]+'''    for raw in &cases {
        let t=original(raw);
        println!("{}",u32::from(t!=android_tail(raw)));
    }
}
'''
    (w/'tail_control.rs').write_text(src)
    s=(oracle/'adapter/android.rs').read_text()
    s=s[s.index('fn android_tail('):]
    i=s.index('    let mut tmp =')
    j=s.index('                return String::from_utf8(data).unwrap();')
    end=s.index('\n',j)
    result={}
    for fault,body in [('skip',s[:i]+'    String::new()\n}\n'),
                       ('replace',s[:j]+'                return String::from("replacement diagnostic");'+s[end:])]:
        (w/'typed_tail.rs').write_text(body)
        run.link(w/'tail_control.rs','tail_control','-L','.','-lstatic=manual')
        answers=run.run(w/'tail_control').splitlines()
        assert len(answers)==130 and '1' in answers
        result[fault]=answers.count('1')
    (w/'typed_tail.rs').write_text(s)
    run.report['stderr_controls']=result
    print('Diagnostic controls',result,flush=True)
