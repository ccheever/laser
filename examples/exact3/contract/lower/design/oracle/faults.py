"""One independent single-bit return corruption per exported design function."""
from pathlib import Path
import json, hashlib, re, subprocess, os
from join_design import build, root
from design_replay import replay
from tool_identity import identity, require_unchanged

def bodies(text):
    return {m[1]:m[0].rstrip() for m in re.finditer(
        r'^pub fn (\w+)\(.*?\n(?:  [^\n]*\n|\n)*',text+'\n',re.M)}

def assemble(source,rows):
    tests=bodies(replay(rows))
    code=[source]
    checks={}
    for path in (root/'sources.txt').read_text().split():
        for name,body in bodies((root/path).read_text()).items():
            # All callers see the original implementation, except the
            # copied tests for this single fault. They run the full body
            # with only the low bit of its final return inverted.
            stem='fault_'+name
            header,answer=body.rsplit('\n  return ',1)
            assert '\n' not in answer
            fault=('not ('+answer+')' if '-> bool:' in body.splitlines()[0] else '('+answer+')^1')
            code.append(header.replace('pub fn '+name+'(', 'fn '+stem+'(')+'\n  return '+fault)
            witnesses=[]
            for test,case in tests.items():
                if name+'(' not in case: continue
                trial=stem+'_'+str(len(witnesses))
                code.append(case.replace('pub fn '+test+'(', 'fn '+trial+'(').replace(name+'(',stem+'('))
                witnesses.append('  if not '+trial+'(): return true')
            assert witnesses,name
            code.append('pub fn test_cl_reject_'+name+'() -> bool:\n  facets fuel\n'+'\n'.join(witnesses)+'\n  return false')
            checks[name]=len(witnesses)
    return '\n\n'.join(code)+'\n',checks

def main():
    pin=identity()
    work=Path(os.environ['CARGO_TARGET_DIR'])/'lower_design_faults'
    work.mkdir(parents=True,exist_ok=True)
    source=build(work)
    rows=[]
    for path in ('vectors.tsv','private.jsonl'):
        rows.extend((root/'oracle'/path).read_text().splitlines())
    suite,checks=assemble(source,rows)
    (work/'faults.lsrk').write_text(suite)
    cmd=[os.environ['LASER'],'test','faults.lsrk','--json']
    p=subprocess.run(cmd,cwd=work,capture_output=True,text=True)
    output=p.stdout+p.stderr
    (work/'faults.log').write_text(output)
    if p.returncode:
        print(output[-1500:],flush=True)
        raise SystemExit(p.returncode)
    from test_report import checked_tests
    passed=checked_tests(output,'faults.lsrk')
    expected={'test_cl_reject_'+name for name in checks}
    expected.update(re.findall(r'^fn (test_sc_\w+)\(',source,re.M))
    if expected!=passed:
        raise SystemExit('missing return fault witnesses')
    require_unchanged(pin,'design faults')
    report=dict(pin,command='laser test faults.lsrk --json',refused=len(checks),compared=checks,
                source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                suite_sha256=hashlib.sha256(suite.encode()).hexdigest())
    (root/'oracle/faults.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    main()
