"""Compare the final libtest failure lists. Nested reports belong to their caller."""
from pathlib import Path
import re

def failures(text):
    result={}
    parts=re.split(r'(?m)^ *Running (.*?\.rs) \(',text)[1:]
    for target,section in zip(parts[::2],parts[1::2]):
        rows=list(re.finditer(r'^test result: (\w+)\. \d+ passed; (\d+) failed;',section,re.M))
        if not rows or rows[-1][1]!='FAILED': continue
        last=rows[-1]
        listing=section[:last.start()].rsplit('\nfailures:\n',1)[-1]
        names=re.findall(r'^    (\S+)\s*$',listing,re.M)
        if len(names)!=int(last[2]):
            raise ValueError(f'{target} incomplete final failure list: {names}')
        for name in names:
            panic=re.search(r"thread '"+re.escape(name)+r"' (?:\(\d+\) )?panicked at ([^\n]+)",section)
            result[(target,name)]=panic[1] if panic else None
    return result

def compare(text,baseline,failed):
    observed=failures(text)
    stock=failures(baseline)
    assert len(observed)==failed,(len(observed),failed)
    def rows(keys,table):
        return [dict(target=t,test=n,panic=table[t,n]) for t,n in sorted(keys)]
    matched={key for key,site in observed.items() if site and stock.get(key)==site}
    return dict(matched=len(matched),stock_failures=len(stock),
                unexpected=rows(observed.keys()-matched,observed),
                stock_only=rows(stock.keys()-observed.keys(),stock))

def check_parser(baseline):
    # Force a different panic location for one real test without changing
    # the number of failures. The same comparison must reject it.
    stock=failures(baseline)
    key,site=next((k,v) for k,v in stock.items() if v)
    changed=baseline.replace(site,'changed-location')
    delta=compare(changed,baseline,len(stock))
    assert any((r['target'],r['test'])==key for r in delta['unexpected'])

def annotate_nested(part):
    # Mark inner libtest output as quoted log text. The last summary is the
    # Cargo target. Keep panic lines verbatim for diagnosis.
    summaries=list(re.finditer(r'^test result: .*$',part,re.M))
    for row in reversed(summaries[:-1]):
        start=part.rfind('\nrunning ',0,row.start())
        if start<0: continue
        chunk=re.sub(r'^(running |test )',r'[nested] \1',part[start:row.end()],flags=re.M)
        part=part[:start]+chunk+part[row.end():]
    return part

def assess(result):
    """Separate the differential verdict from a green package suite."""
    web='exact-static-web'
    server='exact-sdui-server'
    base='stock-'+server
    def output(name):
        item=result[name]
        assert item['targets']>0 and item['passed']>0,name
        if not item['exit']:
            assert item['failed']==0
            return ''
        assert item['exit']==101 and item['failed']>0,(name,item['exit'])
        text=Path(item['output']).read_text()
        assert len(failures(text))==item['failed'],name
        assert 'error: doctest failed' not in text
        return text
    lead=Path('../oracle/failures/stock-exact-static-web.txt').read_text()
    check_parser(lead)
    fresh=output(base)
    assert result[server]['targets']==result[base]['targets']
    for name in (base,server):
        demo=result[name]['demo']
        assert demo['test']=='sdui_demo_runs_all_three_routes_live_in_chromium_with_zero_csp_errors'
        assert demo['outcome'] in ('ok','FAILED')
        if not result[name]['failed']: assert demo['outcome']=='ok'
    assert result[base]['demo']['runner']==result[server]['demo']['runner']
    extra=Path('oracle/failures/stock-authored_data.txt')
    other=extra.read_text()
    def binding_error(text):
        marker='---- every_browser_fixture_script_parses_without_a_browser stdout ----'
        body=text.partition(marker)[2].split('\n---- ',1)[0]
        return 'Cannot find native binding' in body and '@rolldown/binding-linux-x64-gnu' in body
    assert binding_error(other)
    report={}
    for name,control in ((web,lead),(server,fresh)):
        item=result[name]
        observed=output(name)
        primary=compare(observed,control,item['failed'])
        assert primary==item['comparison'],name
        unexpected=primary['unexpected']
        reproduced=[]
        if name==web and unexpected and binding_error(observed):
            # The lead's web log predates the missing Linux binding.
            # Only the same failed case, location and cause qualify.
            stock=failures(other)
            for row in unexpected:
                key=row['target'],row['test']
                if (key==('tests/authored_data.rs','every_browser_fixture_script_parses_without_a_browser')
                    and row['panic'] and stock.get(key)==row['panic']):
                    reproduced.append(row)
            unexpected=[r for r in unexpected if r not in reproduced]
        report[name]=dict(primary_matches=primary['matched'],supplemental_matches=reproduced,
                          unexpected=unexpected,exit=item['exit'])
    return dict(passed=not any(r['unexpected'] for r in report.values()),
                suites_passed=not result[web]['exit'] and not result[server]['exit'],
                supplemental=str(extra),packages=report)
