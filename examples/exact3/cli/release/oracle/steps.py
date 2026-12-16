import shutil

def install(oracle,target):
    text=target.read_text()
    first=text.index('fn emit_step_event(')
    last=text.index('\n}',first)+2
    target.write_text(text[:first]+(oracle/'adapter/step.rs').read_text()+text[last:])

def compare(run,oracle,w,capture=False):
    src=(run.tree/'cli/src/ops/release.rs').read_text()
    start=src.index('fn emit_step_event(')
    original=src[start:src.index('\n}',start)+2]
    original=original.replace('fn emit_step_event(event: &StepEvent)', 'pub(super) fn emit_line(event: &StepEvent, mut err: impl std::io::Write)')
    original=original.replace('let mut err = std::io::stderr().lock();','')
    assert 'stderr' not in original
    (w/'original_step.rs').write_text(original)
    adapter=(oracle/'adapter/step.rs').read_text()
    (w/'step.rs').write_text(adapter.replace('fn emit_line(', 'pub(super) fn emit_line('))
    shutil.copy(oracle/'step_cases.rs',w)
    run.link(w/'step_cases.rs','step_cases','-L','.','-lstatic=manual',crates=('exact_apple_stamp',))
    result=run.run(w/'step_cases')
    if capture:(oracle/'step.jsonl').write_text(result)
    assert result.encode()==(oracle/'step.jsonl').read_bytes()
    run.report['step_cases']=result.count('\n')
    print('Step events',run.report['step_cases'],flush=True)

def controls(run,oracle,w):
    text=(oracle/'adapter/step.rs').read_text().replace('fn emit_line(', 'pub(super) fn emit_line(')
    first=text.index('    let n = loop {')
    last=text.index('    loop {\n        match state.field',first)
    # Emit a different, well-formed event. Preserve the real writer.
    packet='''    let replacement = br#"{"event":"build.step","step":"different","phase":"start"}"#;
    let n = replacement.len()+1;
    line[..n-1].copy_from_slice(replacement);
    line[n-1]=10;
    state.field=6;
'''
    harness=(oracle/'step_cases.rs').read_text().replace('assert_eq!(a,b);','if !fail {println!("{}",u32::from(a!=b));}').replace('if !fail {\n                println!("{}",json!', 'if false {\n                println!("{}",json!')
    assert 'assert_eq!(a,b);' not in harness and 'if false' in harness
    (w/'control_step.rs').write_text(harness)
    results={}
    for name,pos in [('skip',first),('replace',last)]:
        (w/'step.rs').write_text(text[:pos]+packet+text[last:])
        run.link(w/'control_step.rs','control_step','-L','.','-lstatic=manual')
        answers=run.run(w/'control_step').splitlines()
        assert len(answers)==51 and set(answers)=={'1'}
        results[name]=len(answers)
    run.report['step_controls']=results
    print('Step controls',results,flush=True)
