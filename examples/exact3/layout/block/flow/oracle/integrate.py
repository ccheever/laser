from pathlib import Path
from collections import Counter
import re
from run import suite, workspace, tmp

def probe(label,link):
    src=workspace(label)/"layout/block/src/flow.rs"
    code=src.read_text()
    test=Path("flow/oracle/bypass.rs").read_text()
    if link:
        test=test.replace("relative_offset(","flow_relative(")
        for name,route,reply in [("align_wire","align","0"),("call","child","self"),("flow_relative","relative","Ok(pt(0,0))")]:
            assert code.count("fn "+name+"(")==1
            i=code.index("{",code.index("fn "+name+"("))+1
            code=code[:i]+f'if FLOW_DISABLED.with(|slot|slot.get()=="{route}"){{return {reply};}}'+code[i:]
        assert "static ALIGNMENT" not in code and "struct Alignment" not in code
        needle="lb_native::lb_flow_dispatch(tag,&row).unwrap()"
        assert code.count(needle)==1
        code=code.replace(needle, '''
            if FLOW_DISABLED.with(|s|s.get()=="dispatch"){return 0;}
            let result=lb_native::lb_flow_dispatch(tag,&row).unwrap();
            if FLOW_DISABLED.with(|s|s.get()=="replace"){return 0;}
            result''')
    src.write_text(code+test)
    stats,data=suite(label,"block",link,["--lib","flow::flow_faults"])
    answers={}
    for route,flag,value in re.findall(rb"flow-bypass (\w+) (\w+) (-?\d+)",data):
        answers.setdefault(route.decode(),{})[flag.decode()]=int(value)
    assert stats["passed"] and answers.keys()=={"align","child","relative","dispatch","replace"}
    return answers

def skipped(link):
    stock=probe("reference",None)
    adapter=probe("parity",link)
    for name,value in adapter.items():
        assert stock[name]["true"]==stock[name]["false"]==value["false"]!=value["true"],(name,stock,adapter)
    return adapter

def feature_cases(link):
    src=tmp/"parity/layout/block/src/flow.rs"
    code=src.read_text()
    for name in ("align_wire","dispatch_wire","call","flow_relative"):
        i=code.index("{",code.index("fn "+name+"("))+1
        code=code[:i]+f'eprintln!("lb-flow {name}");'+code[i:]
    src.write_text(code)
    cases={}
    for selection in (["--test","features","block_justify::"],["--test","measured_leaves"]):
        stats,data=suite("parity","block",link,selection)
        found={}
        for name,log in re.findall(rb"(?ms)^test ([\w:]+) \.\.\. (.*?)ok$",data):
            calls=Counter(m.decode() for m in re.findall(rb"lb-flow (\w+)",log))
            assert calls,name
            found[name.decode()]=dict(calls)
        assert stats["passed"]==len(found)>0
        cases.update(found)
    assert any(c.get("dispatch_wire",0)>0 for c in cases.values())
    return cases
