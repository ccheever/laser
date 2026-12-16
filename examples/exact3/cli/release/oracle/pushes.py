import shutil
from pathlib import Path

def contents(oracle):
    rows=(oracle.parent/'vendor/containment/rows.rs').read_text()
    assert rows.count('use crate::*;')==1
    return ('#[allow(dead_code)]\nmod push_schema {\n'+rows.replace('use crate::*;','use exact_module_schema::*;')+
            '\n}\n'+(oracle/'adapter/push.rs').read_text())

def install(oracle,target):
    s=target.read_text()
    a=s.index('pub fn push(')
    b=s.index('/// '+chr(96)+'exact symbolicate',a)
    target.write_text(s[:a]+contents(oracle)+'\n'+s[b:])

def compare(run,oracle,w,capture=False):
    (w/'push.rs').write_text(contents(oracle))
    shutil.copy(oracle/'push_cases.rs',w)
    run.link(w/'push_cases.rs','push_cases','-L','.','-lstatic=manual',crates=('serde','exact_delivery','exact_module_schema'))
    result=run.run(w/'push_cases')
    if capture:(oracle/'push.jsonl').write_text(result)
    assert (oracle/'push.jsonl').read_bytes()==result.encode()
    run.report['push_cases']=len(result.splitlines())
    print('Push',run.report['push_cases'],flush=True)
    documents=run.run(w/'push_cases','documents')
    if capture:(oracle/'documents.jsonl').write_text(documents)
    assert documents.encode()==(oracle/'documents.jsonl').read_bytes()
    run.report['receipt_documents']=len(documents.splitlines())
    total,passed,invalid=map(int,run.run(w/'push_cases','generated').split())
    assert total==1000000 and 0<passed<invalid<total
    run.report['generated_push']=dict(cases=total,successes=passed,invalid_profiles=invalid)
    print(run.report['generated_push'],flush=True)

def controls(run, oracle, w):
    """Run with a known good but unrelated receipt or pair of the same kind."""
    import json, os
    import vectors_receipt
    samples = {}
    for tag, left, right, pair in vectors_receipt.cases(oracle):
        samples.setdefault(tag, (list(bytes([tag])+left), list(pair)))
    body = contents(oracle)
    def insert(anchor, patch, before=True):
        nonlocal body
        assert body.count(anchor)==1
        body=body.replace(anchor, patch+'\n'+anchor if before else anchor+'\n'+patch)
    for i, (op, anchor, after, state, native, result) in enumerate([
        ('receipt','let n = k::xcli_push_receipt','dst.truncate(n as usize);',
         '!state.is_empty()','!native.is_empty()','Ok(vec!'),
        ('pair','let n = k::xcli_push_pair','bytes.truncate(n as usize);',
         'op==3','op==4','vec!')
    ]):
        for mode in ('skip','replace'):
            def ret(tag):
                return result+str(samples[tag][i])+(')' if not i else '')
            insert(anchor if mode=='skip' else after,
                   f'if control("{mode}_{op}") {{ if {state} {{return {ret(2)};}} if {native} {{return {ret(3)};}} }}',
                   mode=='skip')
    body+='\nfn control(name:&str)->bool {std::env::var("XCLI_FAULT").as_deref()==Ok(name)}\n'
    (w/'push.rs').write_text(body)
    main=(oracle/'push_cases.rs').read_text()
    start=main.index('        assert_eq!(',main.index('let actual = push_driver('))
    end=main.index('        println!(',start)
    # Compare the public results, without using private traces as the oracle.
    main=main[:start]+main[end:].replace('reference.','actual.')
    (w/'receipt_control.rs').write_text(main)
    run.link(w/'receipt_control.rs','receipt_control','-L','.','-lstatic=manual')
    def public(rows):
        return [r[2:] for r in map(json.loads,rows.splitlines())]
    expected=public((oracle/'push.jsonl').read_text())
    assert public(run.run(w/'receipt_control'))==expected
    denied={}
    for op in ('receipt','pair'):
        for mode in ('skip','replace'):
            fault=mode+'_'+op
            os.environ['XCLI_FAULT']=fault
            try: actual=public(run.run(w/'receipt_control'))
            finally: del os.environ['XCLI_FAULT']
            assert len(actual)==len(expected)
            denied[fault]=sum(a!=b for a,b in zip(actual,expected))
            assert denied[fault],fault
    print('Refused receipt adapter faults',denied,flush=True)
    run.report['receipt_faults']=denied
    (w/'push.rs').write_text(contents(oracle))
