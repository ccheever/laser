import json
from pathlib import Path
import shutil
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'oracle'))
from group_runner import evidence, finish, laser, oracle, repo, run, rust, work

src = rust/'contract/cli/src/sources'
tests = rust/'contract/cli/tests/it'


def capture():
    body = (src/'members.rs').read_text()
    rule = body[body.index('let relative ='):body.index(' {',body.index('if !relative'))]
    assert rule.count('if !relative') == 1
    (work/'predicate.rs').write_text('fn allowed(written: &str) -> bool {\n'+
        rule.replace('if !relative','!(!relative')+')}\n')
    shutil.copyfile(tests/'members.rs', work/'members.rs')
    shutil.copyfile(oracle/'member.rs', work/'member.rs')
    run(2,'oracle_build',['rustc','--edition=2024','member.rs','-o','member'])
    raw = run(2,'oracle_members',['./member'])
    vectors = oracle/'members.tsv'
    if '--capture' in sys.argv:
        vectors.write_text(raw)
    assert raw == vectors.read_text()
    rows = [line.split('\t') for line in raw.splitlines()]
    evidence['rungs']['2'][-1]['comparisons'] = len(rows)
    return 'pub fn test_cli_import_member_paths() -> bool:\n' + ''.join(
        f'\tif cli_link_members(b{json.dumps(path)})!={ok}: return false\n'
        for ok,path in rows)+'\treturn true\n'


def replay():
    report = json.loads(run(2,'replay',[laser,'test','replay.lsrk','--json']))
    assert report['ok'] and report['passed'] and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1]['passed']=report['passed']


def main():
    evidence['rustc_version']=run(2,'rustc',['rustc','--version']).strip()
    cases = capture()
    from stage import stage
    source = stage(repo,work)
    (work/'imports.lsrk').write_text(source)
    (work/'replay.lsrk').write_text(source+'\n'+cases)
    run(1,'build',[laser,'build','imports.lsrk','--release','--lean',
                   '--emit-abi','abi','--static-lib','libimports.a'])
    run(1,"verify",[laser,"verify","imports.lsrk","--lean"])
    from recovery import observe, edits
    cases += observe() + edits()
    cases += (repo/"recovery_test.lsrk").read_text()
    cases += (repo/"walk_test.lsrk").read_text()
    if "bench" in sys.argv:
        print(run(2,"bench",["./recovery","bench"]))
        return
    (work/"replay.lsrk").write_text(source+"\n"+cases)
    replay()
    (work/'fault.lsrk').write_text(source.replace('b"../"','b"xx/"')+'\n'+cases)
    fault=json.loads(run(2,'mutation',[laser,'test','fault.lsrk','--json'],exits=(1,)))
    assert fault['failed']>0

finish(main)
