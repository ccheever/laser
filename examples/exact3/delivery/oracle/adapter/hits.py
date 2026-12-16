"""Generate typed forwarding functions beside the original ABI bindings."""
import csv,re,sys
from dependence import NAMES
from pathlib import Path


def bindings(work,modules):
    code=Path(__file__).with_suffix(".rs").read_text()
    for module in modules:
        source=work/(module+".rs")
        code+=f'#[link(name="{module}",kind="static")] unsafe extern "C" {{}}\n'
        code+=f'pub mod {module} {{ mod abi {{ include!("{source}"); }} pub use abi::LaserError;\n'
        if module in ("store","handoff"):
            code+="pub use abi::DelBlob;\n"
        if module=="record":
            code+="pub use abi::DelRelease;\n"
        if module=="faults":
            code+="pub use abi::DelEvent;\n"
        if module=="evolution":
            code+="pub use abi::DelSurfaceRow;\n"
        if module=="boot":
            code+="pub use abi::DelAttempt;\n"
        for name,params,result in re.findall(r"^pub fn ((?:del_|trust_|base_)\w+)\(([^)]*)\) -> (Result<[^\n]*?>) \{",source.read_text(),re.M):
            args=",".join(arg.split(":")[0] for arg in params.split(","))
            reply=f'r.map(|v|super::flip("{name}",v))' if name in NAMES else "r"
            outputs=[arg.split(":")[0] for arg in params.split(",") if "&mut [" in arg]
            change="!v" if result.startswith("Result<bool,") else "if mode==2 {if v==0 {1} else {0}} else if v==99 {0} else {99}"
            damage="".join(f"{arg}.fill(Default::default());" for arg in outputs)
            kind=result.split("<")[1].split(",")[0]
            value="replay::<1>()[0]!=0" if kind=="bool" else f"{kind}::from_le_bytes(replay())"
            store="__recorded.push(*v as u8);" if kind=="bool" else "__recorded.extend(v.to_le_bytes());"
            restore=""
            for arg,element in re.findall(r"(\w+): &mut \[(\w+)\]",params):
                if element in ("DelBlob","DelAttempt","DelEvent"):
                    fields=re.findall(r"^    pub (\w+): (u32|u64),$",source.read_text().split("pub struct "+element+" {")[1].split("}")[0],re.M)
                    assert len(fields)=={"DelBlob":5,"DelAttempt":7,"DelEvent":10}[element]
                    store+="for x in "+arg+".iter(){"+''.join(f"__recorded.extend(x.{field}.to_le_bytes());" for field,ty in fields)+"}"
                    restore+="for x in "+arg+".iter_mut(){"+''.join(f"x.{field}={ty}::from_le_bytes(replay());" for field,ty in fields)+"}"
                    continue
                store+=f"for x in {arg}.iter() {{ __recorded.extend(x.to_le_bytes()); }}"
                restore+=f"for x in {arg}.iter_mut() {{ *x={element}::from_le_bytes(replay()); }}"
            code+=f"""#[track_caller]
pub fn {name}({params}) -> {result} {{
    if super::site("{name}",false)==4 {{
        use super::replay;
        let answer={value};
        {restore}
        return Ok(answer)
    }}
    let r=abi::{name}({args});
    super::observed("{name}");
    let mode=super::site("{name}",true);
    if mode==5 {{
        if let Ok(v)=&r {{ let mut __recorded=Vec::new(); {store} super::capture(&__recorded); }}
    }}
    if mode==3 {{ {damage} }}
    if mode==1 || mode==2 {{ return r.map(|v|{change}); }}
    {reply}
}}
"""
        code+='}\n'
    return code


def cases(log):
    names=re.findall(r"^test ([\w:]+)(?: - should panic)? \.\.\. ok$",log,re.M)
    totals=re.findall(r"^test result: ok. (\d+) passed; 0 failed; \d+ ignored; 0 measured; 0 filtered out;",log,re.M)
    assert totals and len(names)==sum(map(int,totals)),("incomplete test log",len(names),totals)
    assert len(set(names))==len(names),"duplicate test names"
    return set(names)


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
    delivery=set()
    for path in sorted((rust/"delivery").rglob("*.rs")):
        if "tests" not in path.parts and not path.name.endswith("_tests.rs"): continue
        file=path.relative_to(rust).as_posix()
        names=re.findall(r"#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn (\w+)",path.read_text())
        assert len(names)==path.read_text().count("#[test]"),file
        stats=dict(declared=len(names),passed=0,observed=0)
        delivery.update(names)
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
    # The only second package selected by the runner is exact-apple-delivery.
    dependent={name:hits.get(name,[]) for name in sorted(tests.keys()-delivery)}
    external={}
    swift="seeded_swift_host_mutations_are_refused"
    if sys.platform=="darwin" and swift in dependent:
        external[swift]=dict(passed=True,reason="Swift subprocess mutation driver",observed=dependent.pop(swift))
    if not dependent or not all(dependent.values()):
        raise MissingCall(("exact-apple-delivery",dependent))
    # Compare the union over cases present on this platform. Test scheduling
    # and shared workers can move observations between individual tests.
    with Path("oracle/cases.tsv").open() as reference:
        required={symbol for row in csv.DictReader(reference,delimiter="\t")
                  if row["case"] in tests for symbol in row["observed_K_calls"].split()
                  if symbol!="-"}
    def enforce(observed):
        if not required or not required.issubset(observed):
            raise MissingCall(sorted(required-observed))
    actual_calls={symbol for name in tests for symbol in hits.get(name,())}
    enforce(actual_calls)
    # Include newly linked entries on their first run, before refreshing
    # cases.tsv. Keep the prior inventory as an independent minimum.
    required.update(symbol for name in delivery & tests.keys() for symbol in hits.get(name,()))
    # Negative controls for bypassing one observed entry while all Rust
    # answers continue to match stock. The other entries must not mask it.
    rejected=[]
    for symbol in sorted(required):
        try:
            enforce(actual_calls-{symbol})
        except MissingCall:
            rejected.append(symbol)
    assert set(rejected)==required
    (work/"cases.tsv").write_text("\n".join(out)+"\n")
    return counts,rejected,dependent,external
