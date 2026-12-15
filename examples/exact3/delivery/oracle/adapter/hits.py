"""Generate typed forwarding functions beside the original ABI bindings."""
import re
from pathlib import Path


def bindings(work,modules):
    code=Path(__file__).with_suffix(".rs").read_text()
    for module in modules:
        source=work/(module+".rs")
        code+=f'#[link(name="{module}",kind="static")] unsafe extern "C" {{}}\n'
        code+=f'pub mod {module} {{ mod abi {{ include!("{source}"); }} pub use abi::LaserError;\n'
        for name,params,result in re.findall(r"^pub fn ((?:del_|trust_)\w+)\(([^)]*)\) -> (Result<[^\n]*?>) \{",source.read_text(),re.M):
            args=",".join(arg.split(":")[0] for arg in params.split(","))
            code+=f'pub fn {name}({params}) -> {result} {{ let r=abi::{name}({args}); super::observed("{name}"); r }}\n'
        code+='}\n'
    return code


def cases(log):
    return set(re.findall(r"^test ([\w:]+)(?: - should panic)? \.\.\. ok$",log,re.M))


class MissingCall(AssertionError):
    pass


def compare(work,rust,baseline,result):
    actual=cases(result)
    stock=cases(baseline)
    assert stock==actual,(stock-actual,actual-stock)
    hits={}
    for path in (work/"hits").iterdir():
        hits[path.name.split("::")[-1]]=sorted(set(path.read_text().splitlines()))
    tests={n.split("::")[-1]:n for n in stock}
    out=["file\tcase\tpassed_both\tobserved_K_calls"]
    counts={}
    for path in sorted((rust/"delivery").rglob("*.rs")):
        if "tests" not in path.parts and not path.name.endswith("_tests.rs"): continue
        file=path.relative_to(rust).as_posix()
        names=re.findall(r"#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn (\w+)",path.read_text())
        assert len(names)==path.read_text().count("#[test]"),file
        stats=dict(declared=len(names),passed=0,observed=0)
        for name in sorted(names):
            functions=hits.get(name,[])
            passed=name in tests
            stats["passed"]+=int(passed)
            stats["observed"]+=int(passed and bool(functions))
            out.append("\t".join([file,name,str(int(passed))," ".join(functions) or "-"]))
        counts[file]=stats
    for file, stats in counts.items():
        if not file.endswith("/clean_machine.rs"):
            if stats["passed"]!=stats["observed"]:
                raise MissingCall((file,stats))
    assert sum(s["observed"] for s in counts.values())>0
    Path("oracle/cases.tsv").write_text("\n".join(out)+"\n")
    return counts
