import re,struct,lzma
from collections import Counter
from pathlib import Path
from run import workspace,suite,tmp,join
from replay import execute
from sizing_check import tests,run_rows,sources,fixture
from metric_overlay import metrics

def cold(cases,targets):
    # The cold solver may bypass the position phase completely. Verify
    # actual metric arguments and replies on that path independently.
    metrics(workspace("reference"),True)
    stats,data=suite("reference","block",None,[arg for name in targets for arg in ("--test",name)])
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",data)
    wanted=set(run_rows(lzma.decompress(fixture.read_bytes())))
    selected=set()
    for n,body in zip(parts[1::2],parts[2::2]):
        if n.decode() not in cases:continue
        for m in re.finditer(b"LBS1",body):
            p=m.end()
            end=p+88+struct.unpack_from("<I",body,p)[0]
            assert body[end:end+4]==b"LBS!" and body[p:end] in wanted
            selected.add(body[p:end])
            cases[n.decode()]+=1
    assert all(cases.values()),cases
    code,n=tests(sorted(selected))
    return dict(inputs=cases,distinct=len(selected),replay=execute("cold",join(sources)+code,n))
