"""Observe calls in the adapter build, then skip one binding per child process."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import subprocess as sp


def instrument(work, root):
    paths = {}
    required = set()
    used = '\n'.join(p.read_text() for p in (root/'secrets/src').rglob('*.rs'))
    for stem, var, error in [('sec','SECRETS_RS','LaserError::ContractViolation'),
                             ('records','RECORDS_RS','Error::Trap')]:
        src = (work/'native'/(stem+'.rs')).read_text()
        def inject(m):
            name = m[1]
            if name.startswith('sec_') and 'k::'+name+'(' not in used:
                return m[0]
            required.add(name)
            return m[0]+'''
    if let Ok(which) = std::env::var("EXACT_K_SKIP") {
        static TRIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if which == "NAME" && ("NAME" == "sec_prune" || !TRIED.swap(true,std::sync::atomic::Ordering::Relaxed)) {
            eprintln!("SKIPPED NAME");
            return Err(ERROR);
        }
    } else if std::env::var_os("EXACT_K_TRACE").is_some() {
        eprintln!("K_CALLED NAME");
    }
'''.replace('NAME',name).replace('ERROR',error)
        out = work/(stem+'_observed.rs')
        out.write_text(re.sub(r'pub fn (sec_\w+|r#(?:read|write|count))\([^\n]*\) -> Result<[^\n]*> \{',inject,src))
        paths[var]=str(out)
    assert {'sec_name','sec_slot','sec_backup','r#read','r#write'}<=required
    return dict(os.environ,EXACT_K_TRACE='1',**paths), required


def inventory(output):
    cases = {}
    counts = {}
    for m in re.finditer(r'^\s*Running (?:unittests |tests/)[^\n]*? \((.+?)\)\n(.*?)(?=^\s*(?:Running |Doc-tests )|\Z)',output,re.M|re.S):
        path, body = m.groups()
        name=Path(path).name.rsplit('-',1)[0]
        names=sorted(re.findall(r'^test (.*?) [.]{3} ok$',body,re.M))
        count=int(re.search(r'test result: ok[.] (\d+) passed',body)[1])
        assert count==len(names) and count>0,(name,count)
        counts[name]=count
        cases[path]=(names,body)
    assert sum(counts.values())==len(re.findall(r'^test .*? [.]{3} ok$',output,re.M))
    assert cases
    return cases,counts


def bypass(cases, required, root, env, work):
    witnesses={}
    for path, (names,body) in cases.items():
        for section in re.split(r'^---- (.+?) stdout ----$',body,flags=re.M)[1:]:
            if section in names:
                current=section
                continue
            for name in set(re.findall(r'^K_CALLED (\S+)$',section,re.M)):
                witnesses.setdefault(name,[]).append((path,current))
    missing=required-set(witnesses)
    # An unexecuted binding is visible as a gap even when compilation succeeds.
    assert not missing, ('unreached K adapter calls',sorted(missing))
    def reject(name):
        for path,case in sorted(witnesses[name],key=lambda x:(len(x[1]),x[1])):
            cwd=root/('modules/packages/local-auth' if 'exact_pkg_local_auth-' in path else 'secrets')
            result=sp.run([path,'--exact',case,'--test-threads=1'],cwd=cwd,env=dict(env,EXACT_K_SKIP=name),
                          stdout=sp.PIPE,stderr=sp.STDOUT,text=True,timeout=3600)
            if result.returncode==101 and 'SKIPPED '+name in result.stdout and '1 failed' in result.stdout:
                print('rejected binding skip',name,flush=True)
                return name,case
        raise AssertionError(('skip survived',name,witnesses[name]))
    with ThreadPoolExecutor(max_workers=3) as pool:
        return dict(pool.map(reject,sorted(required)))
