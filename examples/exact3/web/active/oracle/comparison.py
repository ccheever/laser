"""Compare the same packages, commands and tests with and without the adapter."""
import hashlib,json,re
from pathlib import Path

def cases(data):
    return set(re.findall(r'(?m)^---- (\S+) stdout ----$',data))

def sites(data):
    return dict(re.findall(r"(?m)^thread '([^']+)' .*?panicked at ([^\n]+):$",data))

def verdict(info,log,control,stock):
    a,b=cases(log),cases(stock)
    ours,theirs=sites(log),sites(stock)
    errors=[]
    for label,item,found,text in [('adapter',info,a,log),('stock',control,b,stock)]:
        if not item['passed'] or item['failed']!=len(found):
            errors.append(label+' missing results')
        if item['exit']!=(101 if found else 0):
            errors.append(label+' unexpected exit')
        if re.search(r'(?m)^error: (?:could not|failed to|process didn.t exit)',text):
            errors.append(label+' infrastructure failure')
    def ran(text):
        # Cargo can write to the same descriptor before a test marker
        # or between the name and status, without an intervening newline.
        # Fixture failures can also print a whole nested libtest transcript.
        # Count names in the outer listing only, with their Cargo targets.
        tests=[]
        for block in re.split(r'(?m)^(?=     Running |   Doc-tests )',text):
            listing=block.partition('\nfailures:\n')[0]
            target=re.match(r'\s*(?:Running|Doc-tests) (\S+)',listing)
            for name,status in re.findall(r'(?m)test (.+?) \.\.\. (.*)$',listing):
                tests.append((target[1] if target else '',name,status.startswith('ignored')))
        # A fixture may launch itself under the same name (dimensions).
        return sorted(set(tests))
    active,reference=ran(log),ran(stock)
    if (info['command']!=control['command'] or active!=reference or
        len(reference)!=sum(control[k] for k in ('passed','failed','ignored'))):
        errors.append('test inventory or command differs')
    if info['ignored']!=control['ignored'] or info['passed']+info['failed']!=control['passed']+control['failed']:
        errors.append('different suite size')
    different=sorted(x for x in a&b if x not in ours or ours[x]!=theirs.get(x))
    if a-b or different: errors.append('adapter-only failure or panic site')
    return dict(same_name_and_location=sorted((a&b)-set(different)),different_location=different,
                only_adapter=sorted(a-b),only_control=sorted(b-a),errors=errors,ok=not errors)

def compare(d,full):
    baseline=json.loads((d/'stock.json').read_text())
    for key in ('rust_pin','rustc','host'): assert baseline[key]==full[key]
    assert baseline['suites']['probe']['comparisons']==full['suites']['probe']['comparisons']
    assert all('failure' not in baseline['suites'][k] for k in ('auth','assigned','probe'))
    result={}
    for key,name in [('dependent','exact-web-routes-check'),('web','exact-static-web')]:
        stock=(d/('stock-'+key+'.log')).read_text()
        log=(d/(key+'.log')).read_text()
        info=full['suites'][key]
        control=baseline['suites'][key]
        row=verdict(info,log,control,stock)
        row['stock']={k:v for k,v in control.items() if k!='failure'}
        row['reference']='same-run stock '+key
        row['failure_names_sha256']=hashlib.sha256('\n'.join(sorted(cases(stock))).encode()).hexdigest()
        result[name]=row
    Path('controls.json').write_text(json.dumps(result,indent=2)+'\n')
    return result
