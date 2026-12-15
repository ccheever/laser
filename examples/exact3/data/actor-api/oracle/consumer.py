"""Prove the actual downstream integration-test crate reaches the K predicate."""
from pathlib import Path
import hashlib, os, re, subprocess as sp

def verify_consumer(work, copy):
    test = 's4_protocol_validate_scene'
    rel = Path('session/verify/tests')/(test+'.rs')
    original = (Path(os.environ['RUST_TREE'])/rel).read_bytes()
    assert (copy/rel).read_bytes() == original
    cmd = ['cargo','test','--offline','--locked','-p','exact-session-verify',
           '--test',test,'--','--test-threads=1']
    def test_all(label):
        result = sp.run(cmd, cwd=copy, stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
        (work/(test+'-'+label+'.log')).write_text(result.stdout)
        return result
    # Relink only the scratch crate. Build scripts, bindings and tests are
    # identical except for the selected static library.
    src = (work/'actor.lsrk').read_text()
    old = 'if request[x+4+j]!=reply[y+4+j]: return ordinal'
    new = 'if request[x+4+j]==reply[y+4+j]: return ordinal'
    assert src.count(old) == 1
    fault = work/'actor_fault.lsrk'
    fault.write_text(src.replace(old,new))
    sp.run([os.environ['LASER'],'build',fault,'--release','--lean',
            '--static-lib',work/'libactor_fault.a'],check=True,capture_output=True)
    script = copy/'data/actor-api/build.rs'
    normal = script.read_text()
    try:
        script.write_text(normal.replace('static=actor','static=actor_fault'))
        bad = test_all('fault')
    finally:
        script.write_text(normal)
    good = test_all('clean')
    target = 'd4_relational_response_predicates_protocol_violation_and_conditional_receipts'
    caught = bad.returncode != 0 and f'test {target} ... FAILED' in bad.stdout
    counts = re.search(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',good.stdout)
    a,b,c = map(int,counts.groups()) if counts else (0,0,0)
    result = dict(command=' '.join(cmd),source_sha256=hashlib.sha256(original).hexdigest(),
                  passed=a,failed=b,ignored=c,exit=good.returncode or int(not caught),
                  mutation=[old,new],mutation_refused=caught,refusing_test=target)
    if not caught:
        result['mutation_output']=bad.stdout[-1500:]
    if good.returncode:
        result['output']=good.stdout[-1500:]
    return result
