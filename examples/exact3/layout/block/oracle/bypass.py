"""R9 negative controls. Change only scratch adapters, after normal integration."""
from pathlib import Path
import re
from run import suite, workspace

entries = {
    "bands": {
        "add": ("add", "()"), "next_bottom": ("next_bottom", "None"),
        "edges": ("edges", "[None, None]"), "free": ("free", "Vec::new()"),
    },
    "geo": {"geometry": ("call<V:Wire>", "V::decode([0;12])")},
    "geometry": {
        "metrics": ("lb_new_metrics", "Ok(Metrics::default())"),
        "dimensions": ("lb_value_query", "[0;21]"),
        "intrinsics": ("lb_frame_invoke", "[0;25]"),
        "empty": ("lb_empty_invoke", "[0;25]"),
    },
    "margin_trim": {"trim": ("resolve", "Ok(Vec::new())")},
    "logical": {
        "vertical_flow": ("lb_flow_apply", "()"),
        "vertical_overflow": ("lb_overflow_apply", "(LayoutRect::default(), None)"),
    },
}


def install(src):
    for module, faults in entries.items():
        path = src/(module+".rs")
        code = path.read_text()
        for route, (name, value) in faults.items():
            signature = "fn "+name+"("
            assert code.count(signature)==1, (module,name)
            pos = code.index("{", code.index(signature))+1
            code = code[:pos]+f'if crate::lb_disabled("{route}") {{return {value};}}'+code[pos:]
        if module=="bands":
            for route, call in (("create","session.create(0).unwrap();"),
                                ("promoted","self.using_tree = session.promoted(0).unwrap();")):
                assert code.count(call)==1
                code = code.replace(call,f'if !crate::lb_disabled("{route}") {{ {call} }}')
        path.write_text(code)


def probe(which, link):
    src = workspace(which)/"layout/block/src"
    if link:
        install(src)
    ready = "self.session.borrow_mut().promoted(0).is_ok()" if link else "!self.using_tree"
    with (src/"bands.rs").open("a") as f:
        f.write("""
#[cfg(test)]
impl Bands {
    pub(super) fn lb_ready(&self) -> bool { """+ready+""" }
    pub(super) fn lb_promoted(&self) -> bool { self.using_tree }
}
""")
    with (src/"lib.rs").open("a") as f:
        f.write("\n"+Path("oracle/bypass.rs").read_text())
    counts,data = suite(which,"block",link,["--lib","lb_adapter_routes"])
    assert counts["passed"]==1
    answers = {}
    for route,flag,answer in re.findall(rb"(?m)^lb-route (\w+) (true|false) (.+)$",data):
        pair = answers.setdefault(route.decode(),{})
        assert flag not in pair
        pair[flag] = answer.decode()
    assert set(answers)=={"create","promoted",*(k for group in entries.values() for k in group)}
    return answers


def check_bypass(link):
    stock = probe("reference",None)
    adapter = probe("parity",link)
    report = {}
    for route,expected in stock.items():
        good = adapter[route][b"false"]
        skipped = adapter[route][b"true"]
        assert expected[b"false"]==expected[b"true"]==good, (route,expected,good)
        assert skipped!=good, ("bypass escaped",route,skipped)
        report[route] = dict(stock=good,skipped=skipped)
    print("Adapter bypasses rejected",len(report),flush=True)
    return report
