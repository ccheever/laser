"""Separate the lane cases and exercise the opt-in tests in disposable directories."""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import sys


def cases(log, traces):
    calls = {}
    for row in traces.split('\n'):
        if '\tweb_' in row:
            thread, name = row.rsplit('\t',1)
            calls.setdefault(thread,set()).add(name)
    group = ''
    rows = {}
    for line in log.splitlines():
        match = re.match(r' +Running tests/(\w+)\.rs ',line)
        if match:
            group = match[1]
            continue
        match = re.match(r'test (\S+) \.\.\. (ok|FAILED|ignored)\b',line)
        if not match:
            continue
        name,status = match.groups()
        owner = group
        if not owner:
            if name.startswith('census_tests::') and name.count('::')==1:
                owner = 'census_tests'
            elif name.startswith('projection::nodes_tests::author::'):
                owner = 'support/author'
            else:
                continue
        rows.setdefault(owner,{})[name] = dict(result=status, bindings=sorted(calls.get(name,())))
    return rows


def hourly(work,tree,assigned,stage,trace,clean):
    # Reuse only binaries Cargo actually ran. Staging the pair also keeps
    # the Duo Lab gate's generated JSON out of Cargo's profile directory.
    root = work/'hourly'
    if root.exists():
        shutil.rmtree(root)
    (root/'tests').mkdir(parents=True)
    binaries = {}
    for target,path in re.findall(r'(?m)^ +Running (.+?\.rs) \(([^\n]+)\)$',assigned):
        if target.endswith('src/lib.rs') or target.endswith('tests/duo_lab_publication.rs'):
            src = Path(path)
            assert Path(os.environ['CARGO_TARGET_DIR']).resolve() in src.resolve().parents
            dest = root/'tests'/src.name
            shutil.copy2(src,dest)
            binaries[Path(target).stem] = dest
    assert set(binaries)=={'lib','duo_lab_publication'}
    run_opt_in(work, tree, binaries, stage, trace, clean)


def run_opt_in(work,tree,binaries,stage,trace,clean):
    from integration import execute
    runner = []
    if sys.platform.startswith('linux'):
        runner = [sys.executable,'-B',str(Path('../oracle/offline.py').resolve())]
    cmd = runner+['cargo','build','--locked','--offline','-p','exact-web-bake','--message-format=json']
    stage['commands'].append(clean(shlex.join(cmd)))
    log,code = execute(work,tree,'bake-build',cmd)
    if code:
        raise RuntimeError(clean(log[-1800:]))
    artifacts = [json.loads(line) for line in log.splitlines() if line.startswith('{')]
    bake, = [a['executable'] for a in artifacts if a['reason']=='compiler-artifact'
             and a['target']['name']=='exact-web-bake' and a.get('executable')]
    assert Path(bake).is_file()
    results = stage['opt_in'] = {}
    for key,case in [('lib','census_tests::'),('duo_lab_publication','prepare_duo_lab_census'),
                     ('duo_lab_publication','duo_lab_census_matches_its_awaited_refusals'),
                     ('duo_lab_publication','duo_lab_publication_matches_its_awaited_refusals')]:
        if key not in binaries:
            continue
        label = ('extra-' if key=='lib' else 'bake-')+case.rstrip(':')
        cmd = [str(binaries[key]),'--ignored',case]
        if key!='lib':
            cmd.append('--exact')
        cmd = runner+cmd
        trace.write_text('')
        env = {} if key=='lib' else {'EXACT_WEB_BAKE':bake}
        # The evaluator's generated Wasm manifest specifies its own release
        # LTO setting. The harness override is only for workspace rlibs.
        if key!='lib':
            cmd = ['env','-u','CARGO_PROFILE_RELEASE_LTO']+cmd
        prefix = '' if key=='lib' else 'EXACT_WEB_BAKE='+shlex.quote(bake)+' '
        stage['commands'].append(clean(prefix+shlex.join(cmd)))
        log,code = execute(work,tree/'web',label,cmd,**env)
        counts = re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        entry = results[case] = dict(exit=code,summary=list(map(int,counts[-1])) if counts else [],
            bindings=sorted({r.split('\t')[-1] for r in trace.read_text().split('\n') if '\tweb_' in r}))
        expected = 3 if key=='lib' else 1
        if code or entry['summary'] != [expected,0,0] or (
                case!='duo_lab_census_matches_its_awaited_refusals' and 'web_census_finish' not in entry['bindings']):
            path=Path('oracle/failures')/(label+'.txt')
            path.parent.mkdir(exist_ok=True)
            path.write_text(clean(log).strip()+'\n')
            entry['failure_output']=str(path)
        print(label,entry['summary'],flush=True)


if __name__ == '__main__':
    from controls import scrub
    work = Path(os.environ['CARGO_TARGET_DIR'])/'census'
    binary, = (work/'hourly/tests').glob('duo_lab_publication-*')
    stage = dict(commands=[])
    run_opt_in(work,work/'reference',{'duo_lab_publication':binary},stage,work/'calls.tsv',
               lambda s:scrub(s,work).strip())
    (work/'bake.json').write_text(json.dumps(stage,indent=2)+'\n')
    if any('failure_output' in row for row in stage['opt_in'].values()):
        sys.exit(1)
