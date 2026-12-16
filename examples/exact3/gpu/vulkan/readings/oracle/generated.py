"""Extract the vocabulary and refusal expressions from the pinned examples."""
import json, re, shutil
from group import S, run, rust

def check():
    examples = rust/"gpu/vulkan/examples"
    runner = (examples/"reading/run.rs").read_text()
    counts = runner[runner.index("for (name, work) in [",runner.index("fn counts(")):]
    tags = re.findall(r'\("([a-z]+)",',counts[:counts.index("] {")])
    matched = (examples/"matched_vulkan.rs").read_text()
    leaves = re.findall(r'dir.join\("([^"]+)"',matched)
    missing, = re.findall(r'\.expect\("([^"]+)"',matched)
    private = (examples/"reading/private.rs").read_text()
    name, = re.findall(r'const NAME: &str = (".*?");',private)
    refuse = private[private.index("let refuse ="):private.index("    if create")]
    reasons = re.findall(r'refuse\((.*?\))\)',private)
    assert len(tags)==5 and len(leaves)==2 and len(reasons)==5
    saved = private[private.index("format!(",private.index("pub fn saved")):private.rindex("})")]
    arms = "".join(f"{i} => refuse({e}),\n" for i,e in enumerate(reasons,1))
    (S/"reference.in").write_text(f"""
const TAGS: [&str;5] = {json.dumps(tags)};
const LEAVES: [&str;2] = {json.dumps(leaves)};
const MISSING: &str = {json.dumps(missing)};
fn message(reason:u32,name:&str,e:&str) -> String {{
    let path=Path::new(name);
    {refuse}
    match reason {{
        0 => {name}.into(),
        {arms}
        6 => {saved},
        _ => unreachable!(),
    }}
}}
""")
    shutil.copyfile("oracle/generated.rs",S/"generated.rs")
    run(["rustc","--edition=2024","-O",S/"generated.rs","-L",f"native={S}/joined",
         "-lstatic=readings","-o",S/"generated"],"generated-build")
    counts = json.loads(run([S/"generated"],"generated"))
    assert all(counts[k]>=1_000_000 for k in ("filter","quad","message"))
    return counts
