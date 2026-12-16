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
