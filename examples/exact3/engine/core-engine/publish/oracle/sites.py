"""Check each installed K call in its consumer, including cfg-disabled arms."""
from pathlib import Path as P
import re, json, collections
from adapter.install import package, modules

# Keep the statement up to the call and the continuation consuming its
# result. An ABI trace alone cannot tell a discarded return from a used one.
def entries(module,text):
    text=text.split('mod publication_guards {')[0]
    names={
      'publisher':('queue','bind settle pending retain extent read raw prepare requests merge discard'),
      'state':('view','header_count header_clear header_has header_remove header_update open register request offer finish active add resolve available freeze matches take'),
      'dialogs':('view','bind_dialog ack_dialog'),
      'covered':('view','width hold seat forget lookup'),
      'submit':('view','refuse refused refused_count refused_at')}
    prefix,methods=names.get(module,('',''))
    pattern=r'\b(?:k|publish_k)::(ce_\w+)\('
    if methods: pattern+=r'|\.('+'|'.join(methods.split())+r')\(0\s*[,)]'
    for m in re.finditer(pattern,text):
        name=m[1] or prefix+'_'+m[2]
        start=text.rfind('\n',0,m.start())+1
        i=text.index('(',m.start())
        level=1
        while level:
            i+=1
            level+=(text[i]=='(')-(text[i]==')')
        end=text.find('\n',i)
        context=' '.join(text[start:end].split())
        yield name,context,m.start(),i+1

def read(tree):
    return {name:(tree/package/f'src/{name}.rs').read_text() for name in modules}

def manifest(sources):
    return {module:[[name,context] for name,context,_,_ in entries(module,text)]
            for module,text in sources.items()}

def expected_manifest(name,projection):
    original=json.loads(P('oracle/'+name+'.json').read_text())
    if projection:
        changes=json.loads(P('oracle/projection-'+name+'.json').read_text())
        if name=='sites':
            assert all(site in changes[module] for module in changes for site in original[module])
        original.update(changes)
    return original

def check(sources,projection=False):
    target=expected_manifest('sites',projection)
    current=manifest(sources)
    for module,expected in target.items():
        if current[module]!=expected:
            delta=collections.Counter(map(tuple,expected))-collections.Counter(map(tuple,current[module]))
            raise ValueError('changed adapter result site in '+module+': '+str(list(delta)[:1]))

    recorded=expected_manifest('consumers',projection)
    actual=consumers(sources)
    if recorded!=actual:
        keys=sorted(k for k in recorded.keys()|actual.keys() if recorded.get(k)!=actual.get(k))
        raise ValueError('changed consumer body: '+', '.join(keys))

def controls(tree,rust):
    sources=read(tree)
    check(sources)
    refused=collections.Counter()
    ignored=collections.Counter()
    for module,text in sources.items():
        stock=(rust/package/f'src/{module}.rs').read_text()
        for op,_,start,end in entries(module,text):
            # Structural controls also cover inactive cfg branches. Delete
            # just the invocation, then discard its payload via Result::map.
            # Neither variant may get as far as the Cargo invocation.
            for result,change in [(refused,text[:start]+text[end:]),
                                  (ignored,text[:end]+'.map(drop)'+text[end:])]:
                alt=dict(sources)
                alt[module]=change
                try: check(alt)
                except ValueError: result[op]+=1
                else: raise AssertionError((module,op))
        if list(entries(module,text)):
            # Restore the entire stock module too, including the bodies
            # whose state layout differs from the K-backed owner.
            alt=dict(sources)
            alt[module]=stock
            try: check(alt)
            except ValueError: pass
            else: raise AssertionError(module)
    assert refused==ignored and refused
    # Also exercise the exact audited substitutions using the real stock
    # guards. These have the same boolean results as K in the positive cases.
    source=sources['publish']
    stock=(rust/package/'src/publish.rs').read_text()
    for before,after in selector_faults(source,stock):
        alt=dict(sources,publish=source.replace(before,after))
        try: check(alt)
        except ValueError: pass
        else: raise AssertionError(before)
    # A call and its immediate continuation can both look correct even
    # when the next statement shadows the value with the Rust expression.
    line='let based=k::ce_publish_delta(true,allowed,false,self.view.last.is_some()).unwrap();'
    assert line in source
    alt=dict(sources,publish=source.replace(line,line+'\n        let based=allowed && self.view.last.is_some();'))
    assert manifest(sources)==manifest(alt)
    try: check(alt)
    except ValueError as error: assert 'consumer body' in str(error)
    else: raise AssertionError('shadowed return')
    return dict(entries=len(refused),sites=sum(refused.values()),skipped_rejected=sum(refused.values()),
                ignored_rejected=sum(ignored.values()),operations=dict(sorted(refused.items())))

def exercise(tree,work,label,entries,log):
    """Run the instrumented Cargo executable with one binding returning early."""
    import os, subprocess
    expected={op for calls in json.loads(P('oracle/sites.json').read_text()).values()
              for op,_ in calls}
    path=work/'early-returns.json'
    refused=json.loads(path.read_text()) if path.exists() else {}
    commands=re.findall(r'^\s*Running .* \((.+)\)$',log.read_text(),re.M)
    assert len(commands)==1, (label,commands)
    binary=P(commands[0])
    if not binary.is_absolute(): binary=tree/binary
    env=os.environ.copy()
    if env.get('CE_TRACE'):
        env['CE_TRACE']=str(work/'negative.tsv')
    for op in sorted(expected-set(refused)):
        cases=[name for name,observed in entries.items() if op in observed and 'should_panic' not in name
               and 'forgets_a_replaced_generation' not in name and 'seeded' not in name]
        if not cases: continue
        case=min(cases,key=lambda c:('publication_guards' not in c,len(entries[c]),c))
        calls=work/'negative.calls'
        calls.unlink(missing_ok=True)
        env.update(CE_SKIP_ENTRY=op,CE_CALLS=str(calls))
        r=subprocess.run([str(binary),'--exact',case],cwd=tree/package,env=env,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        ops=set(calls.read_text().splitlines()) if calls.exists() else set()
        assert case+'\tskipped' in ops and case+'\t'+op not in ops,(op,case,r.stdout[-600:])
        # A Rust test failure or a passing answer without the required
        # operation both fail the gate. Distinguish the two outcomes.
        assert r.returncode in [0,101] and 'test '+case+' ... ' in r.stdout,(case,r.stdout[-600:])
        refused[op]=dict(suite=label,case=case,exit=r.returncode)
    path.write_text(json.dumps(refused,sort_keys=True,indent=2)+'\n')
    print('Early-return probes rejected',len(refused),'of',len(expected),flush=True)

def consumers(sources):
    """Cover shadowing/replacement after a correct-looking call statement."""
    import hashlib
    result={}
    for name,text in sources.items():
        headers=list(re.finditer(r'(?m)^([ \t]*)(?:pub(?:\([^)]*\))? )?fn (\w+)\b',text))
        for op,_,start,_ in entries(name,text):
            for header in reversed(headers):
                if header.start()>start: continue
                body=text[header.start():]
                if body.splitlines()[0].rstrip().endswith('}'):
                    body=body.splitlines()[0]
                else:
                    body=body[:body.index('\n'+header[1]+'}')+2+len(header[1])]
                # Skip an earlier nested helper that has already ended.
                if len(body)>start-header.start(): break
            else: raise AssertionError((name,op))
            key=name+'::'+header[2]
            digest=hashlib.sha256(body.encode()).hexdigest()
            result.setdefault(key,set()).add(digest)
    return {key:sorted(values) for key,values in sorted(result.items())}

def selector_faults(source,stock):
    originals=['allowed && self.view.last.is_some()', 'self.session.is_none() || self.view.status.in_flight()',
               'self.has_resolved_dialog_commands()']
    for before,after in zip(['k::ce_publish_delta(true,allowed,false,self.view.last.is_some()).unwrap()',
        '!k::ce_take_revision(self.session.is_some(),self.view.status.in_flight()).unwrap()',
        'k::ce_publish_effect(false,self.has_resolved_dialog_commands()).unwrap()'],originals):
        assert after in stock and before in source
        if 'delta' in before: after='{let _='+before+'; '+after+'}'
        yield before,after
