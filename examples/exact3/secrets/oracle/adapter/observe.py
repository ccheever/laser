"""Trace the binding contract, omit calls and perturb successful results."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import subprocess as sp


def instrument(work, root):
    paths = {}
    # The inventory is reviewed separately from adapter code. Removing
    # a call must leave an unmet obligation even if there is no call site.
    rows = Path(__file__).with_name('bindings.tsv').read_text().splitlines()[1:]
    required = dict(row.split('\t') for row in rows)
    assert required and len(required) == len(rows)
    seen = set()
    for stem, var, error in [('sec','SECRETS_RS','LaserError::ContractViolation'),
                             ('records','RECORDS_RS','Error::Trap'),
                             ('trail','TRAIL_RS','Error::Trap'),
                             ('held','HELD_RS','Error::Trap')]:
        src = (work/'native'/(stem+'.rs')).read_text()
        def inject(m):
            name = m[2]
            if name not in required:
                return m[0]
            assert name not in seen
            seen.add(name)
            return m[1]+'''
    if std::env::var("EXACT_K_SKIP").as_deref() == Ok("NAME") {
        static TRIED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if "NAME" == "sec_prune" || !TRIED.swap(true,std::sync::atomic::Ordering::Relaxed) {
            eprintln!("SKIPPED NAME");
            return Err(ERROR);
        }
    }
'''.replace('NAME',name).replace('ERROR',error)+m[3]+'''
    let value = RESULT;
    let altered = REPLACEMENT;
    if std::env::var("EXACT_K_ALTER").as_deref() == Ok("NAME") && value != altered {
        eprintln!("ALTERED NAME");
        return Ok(altered);
    }
    if std::env::var_os("EXACT_K_TRACE").is_some() {
        eprintln!("K_CALLED NAME");
        if value != altered { eprintln!("K_CHANGEABLE NAME"); }
    }
    Ok(value)'''.replace('RESULT',m[4]).replace('REPLACEMENT',required[name]).replace('NAME',name)
        out = work/(stem+'_observed.rs')
        pattern = (r'(pub fn (sec_\w+|r#(?:read|write|count|note_hop|link_room|traced_path|trace_same|retain|held_marker|pending_action))\([^\n]*\) -> Result<[^\n]*> \{)'
                   r'(.*?)(?:\n +Ok\((out_ret|pair as u32)\))')
        out.write_text(re.sub(pattern,inject,src,flags=re.S))
        paths[var]=str(out)
    assert seen==set(required), ('missing generated bindings',sorted(set(required)-seen))
    env = dict(os.environ,EXACT_K_TRACE='1',**paths)
    for key in ['EXACT_K_SKIP','EXACT_K_ALTER']:
        env.pop(key,None)
    return env, seen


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


def witnesses(cases,required,marker):
    found={}
    for path,(names,body) in cases.items():
        sections=re.split(r'^---- (.+?) stdout ----$',body,flags=re.M)
        for case,lines in zip(sections[1::2],sections[2::2]):
            assert case in names,case
            for name in set(re.findall('^'+marker+r' (\S+)$',lines,re.M)):
                found.setdefault(name,[]).append((path,case,len(lines)))
    missing=required-set(found)
    assert not missing, (marker,'unreached K adapter calls',sorted(missing))
    return found


def bypass(cases,required,root,env,work):
    called=witnesses(cases,required,'K_CALLED')
    changeable=witnesses(cases,required,'K_CHANGEABLE')
    def reject(job):
        name,mode=job
        choices=called[name] if mode=='SKIP' else changeable[name]
        tag='SKIPPED' if mode=='SKIP' else 'ALTERED'
        # A trace can reach a binding without testing the particular
        # result. Try direct observations before longer filesystem walks.
        first={
            'r#pending_action':'seeded_stage_unlink_eio_preserves_refusal_and_retries_under_the_lease',
            'sec_prune':'try_flight_checks_parent_and_leaf_hardening_and_prunes_superseded_revisions',
            'sec_binding':'seeded_moved_readiness_record_requires_flushing_the_destination_parent',
            'sec_protect':'seeded_exposure_marker_replaces_entries_another_writer_could_remove',
            'sec_private':'seeded_absent_ordinary_delete_preserves_private_permissions',
            'sec_wait':'contract::error_and_wait',
        }.get(name,'') if mode=='ALTER' else ''
        for path,case,_ in sorted(choices,key=lambda x:(not x[1].endswith(first),x[2],x[1])):
            cwd=root/('modules/packages/local-auth' if 'exact_pkg_local_auth-' in path else 'secrets')
            child={**env,'EXACT_K_'+mode:name}
            child.pop('EXACT_K_TRACE')
            result=sp.run([path,'--exact',case,'--test-threads=1'],cwd=cwd,env=child,
                          stdout=sp.PIPE,stderr=sp.STDOUT,text=True,timeout=3600)
            if (result.returncode==101 and tag+' '+name in result.stdout.splitlines()
                    and '1 failed' in result.stdout):
                print('rejected',mode,name,case,flush=True)
                return mode,name,case
        raise AssertionError(('survived',mode,name,choices))
    # Finish every trial even if one binding has no failing witness.
    jobs=[(name,mode) for name in sorted(required) for mode in ('SKIP','ALTER')]
    with ThreadPoolExecutor(max_workers=3) as pool:
        futures=[pool.submit(reject,job) for job in jobs]
    results={'SKIP':{},'ALTER':{}}
    for f in futures:
        mode,name,case=f.result()
        results[mode][name]=case
    assert set(results['SKIP'])==set(results['ALTER'])==required
    return results['SKIP'],results['ALTER']
