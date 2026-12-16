"""Perturb a result *after* K ran. A trace alone never admits an entry."""
import os, re, subprocess, json

def instrument(root,bridge):
    source=bridge.read_text()
    supplies='\n'.join((root/p).read_text() for p in (root/'order').read_text().splitlines() if not p.startswith('vendor/'))
    names=set(re.findall(r'^pub fn (at_\w+)\(',supplies,re.M))
    def add(m):
        name,kind=m[1],m[2]
        if name not in names:return m[0]
        names.remove(name)
        # Choose a safe closed branch. Never turn a rejected build into a
        # product launch, or a refused entitlement into a write operation.
        value={'bool':'!out_ret','i64':'0','u64':'u64::MAX','u32':'0'}[kind]
        value={
            'at_origin_command':'-9223372036854775807','at_origin_build':'4','at_origin_entitle':'5','at_origin_product_archive':'2',
            'at_origin_publish':'6','at_origin_select':'3','at_origin_select_in':'0','at_build_target_origin_archive':'10',
            'at_admit_ios_collection':'6','at_origin_unsupported':'1023',
        }.get(name,value)
        fault='if std::env::var("ORIGIN_CHANGE").as_deref()==Ok("'+name+'") { return Ok('+value+'); }\n    '
        if name in ('at_origin_directory','at_origin_auth_link'):
            fault='if std::env::var("ORIGIN_CHANGE").as_deref()==Ok("'+name+'") && out_ret>0 { dst[out_ret as usize-1]=88; }\n    '
        assert 'Ok(out_ret)'  in m[0],name
        return m[0].replace('Ok(out_ret)',fault+'Ok(out_ret)')
    body=re.sub(r'^pub fn (at_\w+)\([^\n]*\) -> Result<(\w+), LaserError> \{.*?^\}',add,source,flags=re.M|re.S)
    assert not names,names
    bridge.write_text(body)
    return sorted(re.findall(r'ORIGIN_CHANGE"\).as_deref\(\)==Ok\("(\w+)"\)',body))

def check(binary,tree,settings,files,entries,expected,test):
    results={}
    trace=test/'changed.trace'
    for name in entries:
        trace.unlink(missing_ok=True)
        for f in files:f.unlink(missing_ok=True)
        run=subprocess.run([binary,'harvest_origin_vectors','--test-threads=1'],cwd=tree,
                           env=dict(settings,ORIGIN_TRACE=str(trace),ORIGIN_CHANGE=name),
                           stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        assert name in trace.read_text().splitlines(),name
        if run.returncode:
            failed=re.findall(r'^test (.+?) \.\.\. FAILED$',run.stdout,re.M)
            assert failed and run.returncode==101,run.stdout[-600:]
            reason=failed
        else:
            reason=[p.suffix for p,stock in zip(files,expected) if json.loads(p.read_text())!=stock]
        print('output dependency',name,reason,flush=True)
        results[name]=reason
    missing=[name for name,v in results.items() if not v]
    assert not missing,('adapter ignored K result',missing)
    return results
