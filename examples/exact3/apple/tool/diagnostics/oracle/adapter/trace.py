"""R9 at run time: each unmodified test must reach the K entries its subject
owns, and an adapter that returns Rust's answer instead must be refused."""
import json
from collections import defaultdict
from .overlay import work, tool, reference, test, traced, base

def calls(path):
    seen=defaultdict(set)
    if path.exists():
        for line in path.read_text().splitlines():
            name,entry=line.split("\t")
            seen[name].add(entry)
    return seen

def missing(expect,seen,tests=None):
    return {name:sorted(set(want)-seen.get(name,set()))
            for name,want in expect.items()
            if (tests is None or name in tests) and set(want)-seen.get(name,set())}

def function(text,name):
    start=text.index(f"\nfn {name}(")+1
    return text[start:text.index("\n}\n",start)+3]

def check(skipped=()):
    expect=json.loads((base.parent/"trace.json").read_text())
    expect={k:v for k,v in expect.items() if k.split("::")[-1] not in skipped}
    seen={f"{kind}:{name}":v for kind in ("lib","bin")
          for name,v in calls(work/f"trace-{kind}.tsv").items()}
    gaps=missing(expect,seen)
    if gaps:
        raise RuntimeError(f"tests did not reach their K entries: {gaps}")
    binary={k:v for k,v in expect.items() if k.startswith("bin:")}
    main=tool/"src/main.rs"
    kept=main.read_text()
    original=(reference/"main.rs").read_text()
    seeds={
        # Every main.rs entry answers as Rust does without K.
        "rust_main":original,
        # Only the app parser answers as Rust does (audit seed B).
        "rust_parse_app_target":"use exact_diag::ids;\n"+kept.replace(
            function(kept,"parse_app_target"),function(original,"parse_app_target")),
    }
    refused={}
    try:
        for name,text in seeds.items():
            assert text!=kept
            main.write_text(text)
            path=work/f"trace-seed-{name}.tsv"
            result=test("exact-apple-tool",["--bin","exact-apple-tool","--","--test-threads=1"],
                        f"seed-{name}.log",bindings=traced(),trace=path)
            if result["status"] or result.get("passed",0)!=len(binary):
                raise RuntimeError(f"seed {name} did not build and pass as Rust: {result}")
            gaps=missing({k[4:]:v for k,v in binary.items()},calls(path))
            if not gaps:
                raise RuntimeError(f"adapter bypass survived: {name}")
            refused[name]=gaps
            print("bypass seed",name,"refused:",gaps,flush=True)
    finally:
        main.write_text(kept)
    return dict(expected=len(expect),seeds=refused)
