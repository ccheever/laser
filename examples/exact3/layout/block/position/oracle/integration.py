import re,struct,lzma
from collections import Counter
from pathlib import Path
from run import workspace,suite,tmp,join
from replay import execute
from sizing_check import tests,run_rows,sources,fixture
from metric_overlay import metrics
here=Path("position/oracle")

def bypass(label,link):
    src=workspace(label)/"layout/block/src"
    p=src/"lib.rs"
    p.write_text(p.read_text()+'\nstd::thread_local!{static POSITION_SKIP:std::cell::Cell<&\'static str>=const{std::cell::Cell::new("")};}\n')
    p=src/"positioned.rs"
    p.write_text(p.read_text()+(here/"bypass.rs").read_text())
    if link:
        for mod,name,route in [("positioned","query","box"),("position","dispatch","queue")]:
            p=src/(mod+".rs")
            code=p.read_text()
            assert code.count("fn "+name+"(")==1
            i=code.index("{",code.index("fn "+name+"("))+1
            p.write_text(code[:i]+f'if super::POSITION_SKIP.with(|s|s.get()=="{route}"){{return [0;32];}}'+code[i:])
    stats,data=suite(label,"block",link,["--lib","position_routes"])
    result={}
    for route,flag,value in re.findall(rb"position-bypass (\w+) (\w+) (-?\d+)",data):
        result.setdefault(route.decode(),{})[flag.decode()]=int(value)
    assert stats["passed"] and result.keys()=={"box","queue"}
    return result

def cold(cases):
    # The cold solver may bypass the position phase completely. Verify
    # actual metric arguments and replies on that path independently.
    metrics(workspace("reference"),True)
    stats,data=suite("reference","block",None,["--test","flow_and_position"])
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

def feature_cases(link):
    src=tmp/"parity/layout/block/src"
    for mod,name,marker in [("positioned","query","box"),("position","dispatch","frame"),("geometry","lb_new_metrics","metric")]:
        p=src/(mod+".rs")
        code=p.read_text()
        i=code.index("{",code.index("fn "+name+"("))+1
        p.write_text(code[:i]+f'eprintln!("position-call {marker}");'+code[i:])
    result={}
    for test in ["static_position_law","flow_and_position"]:
        stats,data=suite("parity","block",link,["--test",test])
        cases={}
        for name,log in re.findall(rb"(?ms)^test ([\w:]+) \.\.\. (.*?)ok$",data):
            calls=Counter(m.decode() for m in re.findall(rb"position-call (\w+)",log))
            assert calls,name
            cases[name.decode()]=dict(calls)
        assert len(cases)==stats["passed"]>0
        result.update(cases)
    return result
