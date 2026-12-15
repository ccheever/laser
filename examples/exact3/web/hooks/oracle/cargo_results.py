"""Count each Cargo test target once, even if it ran another test process."""
import re

def targets(text):
    # A failure's captured stdout can itself contain a whole libtest report.
    boundary=r'^ +(?:Running (?:(?:tests/)?([^ ]+)\.rs|unittests ([^ ]+)) \(|Doc-tests (\S+))'
    start=list(re.finditer(boundary,text,re.M))
    count=r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;'
    for i,marker in enumerate(start):
        target=next(name for name in marker.groups() if name is not None)
        part=text[marker.end():start[i+1].start() if i+1<len(start) else len(text)]
        reports=list(re.finditer(count,part,re.M))
        if not reports:continue
        report=reports[-1]
        passed,failed,ignored=map(int,report.groups())
        names=[]
        if failed:
            tail=part[:report.start()].rsplit('\nfailures:\n',1)[-1]
            names=sorted(x.strip() for x in tail.splitlines() if x.startswith('    '))
            assert len(names)==failed,(target,names,failed)
        yield target,passed,failed,ignored,names,len(reports)-1

def update(data,text):
    items=list(targets(text))
    if not items:
        assert data['exit'] or data['passed']==0
        return
    data.update(passed=sum(row[1] for row in items),failed=sum(row[2] for row in items),
                ignored=sum(row[3] for row in items),nested_reports=sum(row[5] for row in items),
                targets=len(items),failed_by_target={row[0]:row[4] for row in items if row[2]})
    if 'failures' in data:
        data['failures']=[line for line in text.splitlines() if line.startswith('error:')][:50]
