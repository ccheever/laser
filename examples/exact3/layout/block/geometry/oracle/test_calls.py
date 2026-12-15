"""Count native geometry calls in the three unmodified feature suites."""
from collections import Counter
import re
from run import suite,tmp


def exercised(link):
    src=tmp/"parity/layout/block/src"
    # Run only after the unmodified full test and dependent suites. The
    # diagnostics mark shim entries, never a test case or a Rust answer.
    for module,entries in {
        "geometry":{"lb_new_metrics":"metrics","lb_value_query":"dimensions",
                    "lb_frame_invoke":"intrinsics","lb_empty_invoke":"empty"},
        "geo":{"call<V:Wire>":"geometry"},
        "margin_trim":{"resolve":"trim"},
    }.items():
        path=src/(module+".rs")
        code=path.read_text()
        for name,marker in entries.items():
            start=code.index("{",code.index("fn "+name+"("))+1
            code=code[:start]+f'eprintln!("lb-native {marker}");'+code[start:]
        path.write_text(code)
    results={}
    for name,selection in (("ratio_sizing",["--test","ratio_sizing"]),
                           ("length_math",["--test","features","length_math::"]),
                           ("margin_trim",["--test","features","margin_trim::"])):
        counts,data=suite("parity","block",link,selection)
        cases={}
        for match in re.finditer(rb"(?ms)^test ([a-zA-Z0-9_:]+) \.\.\. (.*?)ok$",data):
            calls=re.findall(rb"lb-native (\w+)",match[2])
            cases[match[1].decode()]=dict(sorted(Counter(c.decode() for c in calls).items()))
        assert counts["passed"]==len(cases) and counts["ignored"]==0,(name,counts,cases)
        assert len(cases)=={"ratio_sizing":5,"length_math":2,"margin_trim":2}[name]
        required={"ratio_sizing":"metrics","length_math":"dimensions","margin_trim":"trim"}[name]
        assert all(calls.get(required,0)>0 for calls in cases.values())
        results[name]=cases
    return results
