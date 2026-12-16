"""Run both Rust trees offline. Backend failures are data and fail the gate."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
import json, re, os
from suites import work,src,rust,checkout,assigned,runtime,suite
from adapter.install import install
import browser, capture, full, probe, form_inputs, exchange_inputs, integrated_bench
from cargo_results import update, targets

def adapter():
    checkout()
    install(work,src,rust)
    (work/'adapter-pin').write_text(os.environ['K_PIN'])
    env=runtime()
    calls=work/'adapter.calls'
    calls.write_text('')
    env['HOOK_CALLS']=str(calls)
    data=assigned('adapter',env)
    (work/'adapter.json').write_text(json.dumps(data,indent=2))
    if not all(name in data for name in ['hooks','submit','form','exchange']):
        raise RuntimeError('Incomplete adapter build. Check the last adapter log before running probes.')
    integrated_bench.measure()
    probe.probe()
    browser.browser()
    form_inputs.collect('adapter')
    exchange_inputs.collect('adapter')
    full.check('adapter-full')

def files(label):
    root=Path((work/(label+'.path')).read_text())
    paths=sorted(p for p in (root/'sites').rglob('*') if p.is_file())
    paths+=sorted(p for p in (root/'out').rglob('*') if p.is_file())
    paths.extend([root/'publication-refusals.json',root/'fixtures.json'])
    return {str(p.relative_to(root)):sha256(p.read_bytes()).hexdigest() for p in paths}

def trace(path):
    calls=Counter()
    threads=set()
    with path.open() as f:
        for row in f:
            thread,entry=row.rstrip('\n').split('\t')
            calls[entry]+=1
            if thread!='-': threads.add(thread)
    return dict(calls=dict(calls),test_threads=len(threads))

def compare_suites(stock,adapter):
    # Compare completed top-level libtest targets only. Captured child
    # reports inside failure text do not contribute a second result.
    def load(label):
        data=json.loads((work/(label+'.json')).read_text())
        text=(work/(label+'.log')).read_text(errors='replace')
        reports=sorted((name,p,f,i,names) for name,p,f,i,names,_ in targets(text))
        counts=[sum(r[i] for r in reports) for i in (1,2,3)]
        assert reports and sum(counts[:2])>0,label
        assert counts==[data[k] for k in ('passed','failed','ignored')],(label,counts)
        assert data['exit']==(101 if counts[1] else 0),label
        return reports
    a,b=load(stock),load(adapter)
    return dict(equal=a==b,targets=len(a),stock_only=[r for r in a if r not in b],
                adapter_only=[r for r in b if r not in a])

def compare_browser():
    def outcome(label):
        text=(work/(label+'.log')).read_text(errors='replace')
        names=re.findall(r'^test (\S+) \.\.\. (FAILED|ok)$',text,re.M)
        assert any(t=='form_uses_the_runner_answers_in_chromium' for t,_ in names),label
        messages=[line for line in text.splitlines() if 'standalone form ships' in line
                  or 'error: the form' in line]
        return sorted(names),messages
    return outcome('stock-browser')==outcome('browser')

def results():
    def load(label):
        return json.loads((work/(label+'.json')).read_text())
    def output(label):
        text=(work/(label+'.log')).read_text(errors='replace')
        problems=re.findall(r"thread '([^']+)' .*? panicked at (.*?):\n([^\n]*)",text)
        return [re.sub(r'/Users/[^ ]*|/home/[^ ]*','[scratch]',f'{test} {at} {message}')[:300]
                for test,at,message in problems]
    a,b=files('stock'),files('adapter')
    changed=sorted(k for k in a.keys()|b.keys() if a.get(k)!=b.get(k))
    out=dict(probe=load('probe'),probe_trace=trace(work/'probe.calls'),browser=load('browser'),browser_stock=load('stock-browser'),web_stock=load('stock-full-web'),stock=load('stock'),adapter=load('adapter'),dependent=load('adapter-full-dependent'),
        dependent_stock=load('stock-full-dependent'),web=load('adapter-full-web'),
        assigned_trace=trace(work/'adapter.calls'),full_trace=trace(work/'adapter-full.calls'),
        outputs=dict(stock=len(a),adapter=len(b),differences=len(changed),examples=changed[:10],
                     digest=sha256(json.dumps(a,sort_keys=True).encode()).hexdigest()))
    out['diagnostics']={name:output(name) for name in ['stock-form','adapter-form','stock-full-web','adapter-full-web',
                                                         'stock-full-dependent','adapter-full-dependent']}
    def failures(label):
        text=(work/(label+'.log')).read_text(errors='replace')
        return sorted(re.findall(r'^test (.+) \.\.\. FAILED$',text,re.M))
    update(out['web'],(work/'adapter-full-web.log').read_text(errors='replace'))
    out['same_dependent_failures']=failures('adapter-full-dependent')==failures('stock-full-dependent')
    out['same_dependent_assertions']=sorted(out['diagnostics']['stock-full-dependent'])==sorted(out['diagnostics']['adapter-full-dependent'])
    out['publications']={}
    for label in ['stock','adapter']:
        text=(work/(label+'-exchange.log')).read_text()
        accepted,total=map(int,re.search(r'(\d+)/(\d+) fixture publications accepted',text).groups())
        out['publications'][label]=dict(accepted=accepted,total=total)
        assert total==2*out[label]['fixtures'] and total-accepted==out[label]['refused']
    assert len(a)>0 and len(b)>0
    out['same_form_failures']=sorted(out['diagnostics']['stock-form'])==sorted(out['diagnostics']['adapter-form'])
    from adapter.trace import check,skip_mutations
    calls=set(out['assigned_trace']['calls'])|set(out['full_trace']['calls'])|set(out['probe_trace']['calls'])
    # The batches call these components inside K. Require all batch calls
    # at the Cargo boundary and independent checks for every component.
    out['unseen_at_cargo_boundary']=check(calls)
    out['component_trace']=trace(work/'direct.calls')
    internal={'web_control_hooks','web_hooks_initial','web_hooks_slider','web_hooks_type',
              'web_hooks_events_word','web_hooks_gestures','web_hooks_rows','web_hooks_row_flags',
              'web_hooks_activate'}
    calls|=set(out['component_trace']['calls']) & internal
    missing=sorted(set(check(calls))|set(check(out['component_trace']['calls'])))
    out['unseen']=missing
    out['trace_omissions_detected']=skip_mutations(calls)
    probes=out['probe']['cases']
    out['probe_ok']=all(v['bytes'] and not v['exit'] for v in probes) and len({v['sha256'] for v in probes})==2
    out['downstream_form']=form_inputs.results()
    out['generated_exchange']=exchange_inputs.results()
    out['integrated_benchmark']=load('integrated-bench')
    pairs={name:compare_suites('stock-'+name,'adapter-'+name) for name in
           ('hooks','form','exchange','submit','full-dependent','full-web','downstream')}
    out['stock_comparisons']=pairs
    out['same_browser_result']=compare_browser() and out['browser']['exit']==out['browser_stock']['exit']
    out['stock_equivalent']=all(item['equal'] for item in pairs.values()) and all((
        out['same_browser_result'],out['same_form_failures'],out['same_dependent_failures'],
        out['downstream_form']['same_pages'],out['generated_exchange']['ok'],out['probe_ok'],
        out['browser']['calls']>0,not changed,not missing,
        out['stock']['fixtures']==out['adapter']['fixtures']>0,
        all(out[label][name]['exit']==0 for label in ('stock','adapter')
            for name in ('hooks','submit','exchange'))))
    out['ok']=out['stock_equivalent'] and out['generated_exchange']['ok'] and out['downstream_form']['ok'] and out['probe_ok'] and not out['browser']['exit'] and not changed and not missing and not out['web']['exit'] and not out['dependent']['exit'] and not out['dependent_stock']['exit'] and all(
        out[label].get(n,{}).get('exit')==0 for label in ['stock','adapter'] for n in ['hooks','form','submit','exchange'])
    return out

def before():
    checkout()
    env=runtime()
    data=assigned('stock',env)
    (work/'stock.json').write_text(json.dumps(data,indent=2))
    if 'exchange' not in data or data['exchange']['exit']:
        raise RuntimeError('Incomplete stock build or exchange')
    integrated_bench.preserve()
    browser.browser('stock')
    full.check('stock-full')
    form_inputs.collect('stock')
    exchange_inputs.collect('stock')
    capture.capture()

if __name__=='__main__':
    adapter()
    print(results()['outputs'])
