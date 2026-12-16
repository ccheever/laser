"""Run the entire non-ignored suite in indexed copies. Keep failure output."""
import json, os, re, shutil, subprocess
from pathlib import Path
from integrate import install


def summarize(log, cmd, status, name, work):
    # Some fixture tests spawn the test executable. Only the final summary
    # for each Cargo target belongs to the outer suite.
    targets = re.split(r'^ +(?:Running |Doc-tests )', log, flags=re.M)[1:]
    failures, details, totals = [], [], []
    for target in targets:
        summaries = re.findall(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; 0 measured; 0 filtered out;', target, re.M)
        assert summaries, target[-500:]
        passed, failed, ignored = map(int, summaries[-1])
        assert passed+failed+ignored == int(re.search(r'^running (\d+) tests?', target, re.M)[1])
        totals.append((passed, ignored))
        if failed:
            before, names = target.rsplit('\nfailures:\n', 1)
            cases = re.findall(r'^    (\S+)$', names.split('test result:')[0], re.M)
            assert len(cases) == failed
            failures.extend(cases)
            details.append(before.split('\nfailures:\n', 1)[1].strip())
    assert totals and bool(status) == bool(failures)
    raw = '\n\n'.join(details)
    for path, label in [(work,'$WORK'), (Path(os.environ['TMPDIR']),'$TMPDIR'),
                        (Path.home(),'$HOME')]:
        raw = raw.replace(str(path), label)
    Path('oracle/'+name+'-failures.log').write_text(
        '\n'.join(line.rstrip() for line in raw.splitlines()).strip()+'\n')
    return dict(command=' '.join(cmd), exit=status, targets=len(totals),
                passed=sum(t[0] for t in totals), ignored=sum(t[1] for t in totals),
                failures=sorted(failures))


def suite(tree, work, lib, cargo, name):
    dest = work/('full-'+name)
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(tree, dest, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    extra = install(dest,lib) if name=='adapter' else {}
    # env!("CARGO_MANIFEST_DIR") in the test executable must refer to
    # this indexed workspace, even when an earlier focused run is cached.
    extra['CARGO_TARGET_DIR'] = str(work/('full-'+name+'-build'))
    for args in [['init','-q','-b','main'],['add','-f','.'],
                 ['-c','user.name=Fixture','-c','user.email=fixture@example.invalid','commit','-qm','fixture']]:
        subprocess.run(['git',*args],cwd=dest,check=True)
    cmd = cargo+['--no-fail-fast','--','--test-threads=1']
    logfile = work/('full-'+name+'.log')
    with logfile.open('w') as f:
        p = subprocess.run(cmd,cwd=dest,env=dict(os.environ,**extra),text=True,stdout=f,stderr=subprocess.STDOUT)
    report = summarize(logfile.read_text(errors='replace'),cmd,p.returncode,name,work)
    print(name,report,flush=True)
    return report


def record(reports):
    stock, adapter = (set(reports[n]['failures']) for n in ('stock','adapter'))
    reports['only_adapter'] = sorted(adapter-stock)
    reports['only_stock'] = sorted(stock-adapter)
    Path('oracle/full.json').write_text(json.dumps(reports,indent=2)+'\n')
    return reports


def full(tree,work,lib,cargo):
    return record({n:suite(tree,work,lib,cargo,n) for n in ('stock','adapter')})


if __name__=='__main__':
    from check import tree,work,cargo
    full(tree,work,work/'focus-lib',cargo)
