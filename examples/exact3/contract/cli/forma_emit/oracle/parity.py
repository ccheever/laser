"""Separate the differential result from the strict integrated suite."""
from collections import Counter
import hashlib, re, subprocess
import stage

case=re.compile(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',re.M)
it=re.compile(r'Running tests/it/main\.rs \((.*?)\)')
target=re.compile(r'^\s*Running (.+?) \((.*?)\)\s*$',re.M)

def finish_it(output,label):
    """Re-run only unreported tests after a process abort, without editing them."""
    match=it.search(output)
    if not match:
        raise AssertionError('missing contract it binary')
    binary=stage.tree/match[1]
    cwd=stage.tree/stage.cli
    listing=subprocess.check_output([str(binary),'--list'],cwd=cwd,text=True)
    names=re.findall(r'^(.*): test$',listing,re.M)
    assert names and len(set(names))==len(names)
    observed=output[match.end():].split('     Running ',1)[0]
    done=dict(case.findall(observed))
    missing=[name for name in names if name not in done]
    info=dict(listed=len(names),initial=len(names)-len(missing),recovered=0,aborted=[],commands=[])
    fragments=[]
    def retry(batch):
        args=['--exact','--test-threads=1',*batch]
        p=subprocess.run([str(binary),*args],cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                         text=True,errors='replace')
        info['commands'].append(dict(binary=match[1],args=args,exit=p.returncode))
        fragments.append(p.stdout)
        got=dict(case.findall(p.stdout))
        assert set(got)<=set(batch)
        if p.returncode and 'FAILED' not in got.values() and p.returncode>0:
            raise AssertionError(p.stdout[-1000:])
        done.update(got)
        left=[name for name in batch if name not in got]
        if left:
            if len(batch)>1:
                for name in left: retry([name])
            elif p.returncode<0 and 'stack overflow' in p.stdout:
                info['aborted'].extend(left)
                done[left[0]]='ABORT'
            else:
                raise AssertionError((left,p.returncode,p.stdout[-500:]))
    rest=[name for name in missing if not name.startswith('stack_depth::')]
    for name in missing:
        if name.startswith('stack_depth::'): retry([name])
    for at in range(0,len(rest),64): retry(rest[at:at+64])
    assert set(names)<=set(done)
    info['recovered']=len(missing)-len(info['aborted'])
    info['outcomes']=dict(Counter(done[name] for name in missing))
    (stage.target.parent/(label+'-recovery.log')).write_text('\n'.join(fragments))
    # Keep the original suite log intact. A synthetic line only represents
    # an observed rerun outcome, never a successful return from a crashed test.
    extra=''.join('test '+n+' ... '+done[n]+'\n' for n in missing if done[n]!='ABORT')
    return info,extra

def inventory(output,extra):
    # Key by package and target as well as name. Binary hashes differ.
    rows=[]
    parts=list(target.finditer(output))
    for j,m in enumerate(parts):
        end=parts[j+1].start() if j+1<len(parts) else len(output)
        path=m[2].split('/build/')[-1].split('/')[0]
        part=output[m.end():end]
        if m[1]=='tests/it/main.rs':part+='\n'+extra
        for name,state in case.findall(part):
            rows.append((path+' '+m[1]+' '+name,state))
    return rows

def compare(a,b):
    reasons=[]
    for data in (a,b):
        if data['exit'] not in (0,101) or (data['exit'] and not data['errors']):
            reasons.append('unaccounted Cargo failure in '+data['suite'])
        if not data['dependent']['ok'] or data['dependent']['FAILED']:
            reasons.append('dependent did not pass in '+data['suite'])
        for group in ('forma_gen','forma_export','forma_import','forma_cli'):
            if not data['groups'][group]['ok'] or data['groups'][group]['FAILED']:
                reasons.append(group+' did not pass in '+data['suite'])
    if Counter(b['errors'])-Counter(a['errors']):reasons.append('new failing target')
    if set(b['recovery']['aborted'])-set(a['recovery']['aborted']):reasons.append('new aborted test')
    if len(b['aborts'])>len(a['aborts']):reasons.append('additional process abort')
    if b['failures_by_target'] and Counter(b['failures_by_target'])-Counter(a['failures_by_target']):
        reasons.append('new failed test')
    if a['inventory_sha256']!=b['inventory_sha256']: reasons.append('different test inventories')
    if a['ignored_by_target']!=b['ignored_by_target']: reasons.append('changed ignored tests')
    return reasons

def describe(counts,output,extra):
    rows=inventory(output,extra)
    names=sorted(name for name,state in rows)
    assert names and len(names)==sum(counts['tests'].values()), (len(names),counts['tests'])
    counts['inventory_sha256']=hashlib.sha256('\n'.join(names).encode()).hexdigest()
    counts['failures_by_target']=sorted(n for n,s in rows if s=='FAILED')
    counts['ignored_by_target']=sorted(n for n,s in rows if s=='ignored')
