import re
from pathlib import Path
import os
from adapter.install import install

def tests(crate,work,cargo):
    trace=install(crate,work)
    original=Path(os.environ['RUST_TREE'])/'apple/account-origin'
    for p in (original/'tests').rglob('*.rs'):
        assert p.read_bytes()==(crate/p.relative_to(original)).read_bytes()
    for p in (original/'src').glob('*.rs'):
        text=p.read_text()
        if '#[cfg(test)]' in text: text=text[text.index('#[cfg(test)]'):]
        elif p.name!='ffi_tests.rs': continue
        assert text in (crate/'src'/p.name).read_text()
    output=cargo('test','--no-fail-fast','--lib','--tests')
    (work/'integrated.log').write_text(output)
    names=set(re.findall(r'^test (\S+) \.\.\. ok$', output,re.M))
    calls={}
    for flag in trace.iterdir():
        name,entry=flag.name.rsplit('--',1)
        calls.setdefault(name,set()).add(entry)
    assert calls and names & calls.keys()
    cases={name:sorted(calls.get(name,())) for name in sorted(names)}
    counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',output)
    assert len(names)==sum(int(n) for n,_,_ in counts)
    return dict(passed=len(names),ignored=sum(int(i) for _,_,i in counts),
                reached=sum(bool(entries) for entries in cases.values()),calls=cases)

def swift(work,cargo):
    from swift import run_swift
    output=run_swift(work,cargo)
    cases=sorted(re.findall(r'^test (\S+) \.\.\. ok$',output,re.M))
    assert cases
    return cases

def check_entries(observed):
    required=set('''aa_answer ao_batch ao_scan ao_tell_carrier ao_resume ao_trying ao_lookup ao_explain ao_opening ao_land ao_decode ao_encode ao_engine ao_follow ao_gate
        ao_grants ao_inbox ao_install ao_issue ao_launch ao_after ao_wrote ao_lease ao_loaded ao_next ao_open ao_pump
        ao_read ao_record ao_retire ao_scope ao_settled ao_slot ao_start ao_timeout ao_token
        ao_token_result ao_unlock ao_validate ao_message ao_view_text ao_verdict ao_verdict_stale ao_delay ao_write'''.split())
    import sys
    if sys.platform=='darwin': required.update(['ao_response','ao_sheet','ao_lossy','ao_header_error'])
    assert not required-observed,required-observed
    return required

def verify_entries(work):
    observed={p.name.rsplit('--',1)[1] for p in (work/'trace').iterdir()}
    required=check_entries(observed)
    # Even a bypass that returned the right answer would leave no
    # post-call marker. Exercise that omission separately for each entry.
    for entry in required:
        try:
            check_entries(observed-{entry})
        except AssertionError as error:
            assert error.args==({entry},)
        else:
            raise AssertionError("undetected omission "+entry)
    return sorted(observed), sorted(required)

def bypass(crate,tree,run):
    # The mutation is confined to generated bindings in a throwaway test
    # build. Returning early at every entry must break the first roundtrip.
    path=crate/'src/k.rs'
    original=path.read_text()
    fake,n=re.subn(r'(?m)^pub fn (?:ao_|aa_)\w+\([^\n]+\{\n',
                  lambda m:m[0]+'    return Ok(Default::default());\n',original)
    assert n>0
    try:
        path.write_text(fake)
        output=run('cargo','test','--offline','--locked','-p','exact-apple-account-origin',
            '--lib','carrier::tests::a_header_value_with_a_newline_stays_one_header','--','--exact',
            cwd=tree,reject=True)
        assert 'test result: FAILED. 0 passed; 1 failed' in output,output[-500:]
    finally:
        path.write_text(original)
    return dict(disabled=n,refused=True)
