"""Compile the shipping closure, replacing only Command::status with a recorder."""
import shutil

def bounds(s):
    first=s.index('    let sign = |bundle: &Path, entitlements: &Path| {')
    return first,s.index('    let stamped = match stamp_with_signer(',first)

def install(oracle,target):
    text=target.read_text()
    first,last=bounds(text)
    text=text[:first]+'''    let sign = |bundle: &Path, entitlements: &Path| {
        sign_bundle(bundle, entitlements, std::process::Command::status)
    };
'''+text[last:]
    text=text.replace('if !unsigned && !cfg!(target_os = "macos") {',
        'let signer = k::xcli_sign_choice(unsigned, cfg!(target_os = "macos")).unwrap();\n    if signer == 2 {')
    text=text.replace('(!unsigned).then_some(&sign as &SignBundle)', '(signer == 1).then_some(&sign as &SignBundle)')
    assert 'if signer == 2' in text and '(signer == 1)' in text
    at=text.index('fn profile_refusal(')
    target.write_text(text[:at]+(oracle/'adapter/sign.rs').read_text()+'\n'+text[at:])

def compare(run,oracle,w):
    text=(run.tree/'cli/src/ops/release.rs').read_text()
    first,last=bounds(text)
    closure=text[first:last].split('| {',1)[1].rsplit('};',1)[0]
    closure=closure.replace('let status = std::process::Command::new','let status = run(std::process::Command::new').replace('.status()',')')
    assert 'run(std::process::Command::new' in closure and '.status()' not in closure
    body=(oracle/'adapter/sign.rs').read_text()
    (w/'stock_sign.rs').write_text(body.split(' {',1)[0].replace('fn sign_bundle','fn stock')+' {'+closure+'}\n')
    (w/'sign.rs').write_text(body)
    reader=oracle.parents[1]/'parse/oracle/adapter/parse.rs'
    text=reader.read_text()
    (w/'reader.rs').write_text(text[text.index('pub(crate) struct Reader'):text.index('    fn fix(')]+'}\n')
    shutil.copy(oracle/'sign_cases.rs',w)
    run.link(w/'sign_cases.rs','sign_cases','-L','.','-lstatic=manual',crates=('exact_apple_stamp',))
    cases=int(run.run(w/'sign_cases'))
    assert cases==32
    run.report['sign_cases']=cases
    print('Sign callback',cases,flush=True)

def controls(run,oracle,w):
    # The test command recorder never executes its argument. Vary both
    # initial and final packets while retaining legal framing and paths.
    import struct
    p=oracle/'adapter/sign.rs'
    s=p.read_text()
    probe=(oracle/'sign_cases.rs').read_text().replace('assert_eq!(original,check(i,true));','println!("{}",u32::from(original!=check(i,true)));')
    (w/'fault_sign.rs').write_text(probe)
    def word(x): return struct.pack('<I',x)
    def text(b): return word(len(b))+b
    different=word(1)+text(b'different')+word(0)+word(1)+word(0)
    faults={}
    for label,call,packet in [('request','0, &[],',different),('reply','reply, detail.as_bytes(),',word(2))]:
        first=s.index('    let n = k::xcli_sign_action('+call)
        end=s.index('    let mut r = Reader(',first)
        replace=f'    let n={len(packet)}_i64;\n    bytes[..n as usize].copy_from_slice(&{list(packet)});\n'
        for name,pos in [('skip',first),('replace',end)]:
            (w/'sign.rs').write_text(s[:pos]+replace+s[end:])
            run.link(w/'fault_sign.rs','fault_sign','-L','.','-lstatic=manual')
            result=run.run(w/'fault_sign').splitlines()
            assert len(result)==33 and result[-1]=='32'
            changes=sum(int(n) for n in result[:-1])
            assert changes==(32 if label=='request' else 28)
            faults[label+'_'+name]=changes
    run.report['sign_controls']=faults
    print('Sign controls',faults,flush=True)
