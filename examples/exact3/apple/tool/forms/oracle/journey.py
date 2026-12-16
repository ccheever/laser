"""Recompile the request constructors before any simulated observation."""
import json
from hashlib import sha256
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
from fixture import setup,tree,work

here=Path(__file__).resolve().parent
tests=Path(os.environ["RUST_TREE"])/"apple/tool/tests/navigation_forms"


def part(text,start,end):
    i=text.index(start)
    return text[i:text.index(end,i)]


def commands():
    text=(tests/"commands.rs").read_text()
    names=re.findall(r'#\[test\]\n#\[ignore[^\n]+\]\nfn (\w+)\(',text)
    assert len(names)==7
    header=part(text,"use exact_apple_tool","use serde::Deserialize;")
    code=header+'use crate::exact_session_ios;\nuse std::fs;\n'
    # Keep the original fixture edits, product loops and case order. The
    # map and UIKit postconditions require host results and are never run.
    code+=part(text,"fn "+names[0],"            let map = product.bundle.")
    code+=part(text,'            if carrier == "ordinary" && development','    let map = stock.bundle.')
    code+=part(text,'    profiles.push(("stock-back"','    let result = super::journey::check')
    code+='    super::journey::check(device.id(), &profiles, &scratch.0)\n}\n'
    code+=part(text,"fn "+names[4],"    let journey = super::journey::check")
    code+='    super::journey::check(device.id(), &profiles, &scratch.0)\n}\n'
    code+=part(text,"fn "+names[6],"    let failures: Vec<_> = witnesses")
    code+='    Ok(())\n}\n'
    code+=part(text,"fn check_dialog_commands(","    let mut failures = Vec::new();")
    code+='    super::journey::check(device.id(), &profiles, &scratch.0)\n}\n'
    code+='\npub fn record_all()->Result<()>{\n'
    for name in names:
        code+=f'    let result={name}();\n    crate::emit("end",&["{name}".into(),result.err().map(|e|e.to_string()).unwrap_or_default()]);\n'
    code+='    Ok(())\n}\n'
    return re.sub(r'^#\[(?:ignore[^\n]*|test)\]\n','',code,flags=re.M).replace("exact_apple_tool::","crate::")


def journey():
    text=(tests/"journey.rs").read_text()
    # The original get_args sees the profile JSON produced by serde_json.
    # No process is spawned. Do not report a successful reply or server.
    code=part(text,'#[path = "observer.rs"]','    let mut replies = Replies::start')
    code+=part(text,'        let workspace = root();','        let mut server = Self(created(')
    code+='    let mut cmd=Command::new("bun");\n    cmd'
    code+=part(text,'\n                .arg(workspace.join(', '                .stdin(Stdio::null())')
    code+='''        ;
    crate::emit("bun",&cmd.get_args().map(|a|a.to_str().unwrap().into()).collect::<Vec<_>>());
'''
    code+=part(text,"    let log = observer::observe(", "    replies.running()?")
    code+='    Ok(())\n}\n'
    code+=part(text,"fn created<T>","struct Replies(")
    return code.replace("exact_apple_tool::","crate::")


def stage(folder):
    folder.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(here/"journey.rs",folder/"main.rs")
    (folder/"commands.rs").write_text(commands())
    (folder/"journey.rs").write_text(journey())
    for file in ["observer.rs","products.rs"]:
        source=(tests/file).read_text().replace("exact_apple_tool::","crate::")
        if file=="products.rs":
            source=source.replace("pub(super) fn replace_once(","fn original_replace_once(")
            source+='''
pub(super) fn replace_once(source:&str,anchor:&str,seeded:&str)->Result<String>{
    let result=original_replace_once(source,anchor,seeded);
    let (kind,value)=match &result {Ok(value)=>("ok",value.clone()),Err(err)=>("error",err.to_string())};
    crate::emit("replace",&[source.into(),anchor.into(),seeded.into(),kind.into(),value]);
    result
}
'''
        (folder/file).write_text(source)
    for pattern in ("*.contract","*.swift"):
        for file in tests.glob(pattern):shutil.copyfile(file,folder/file.name)


def harvest():
    env=setup()
    stage(tree/"apple/tool/examples/forms_requests")
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        env["FORMS_SCRATCH"]=tmp
        cmd=["cargo","run","--offline","--locked","--jobs","1","-p","exact-apple-tool","--example","forms_requests"]
        with (work/"forms-build.log").open("w") as log:
            result=subprocess.check_output(cmd,cwd=tree,env=env,stderr=log,text=True)
        assert str(tree) not in result and env["RUST_TREE"] not in result
        rows=[json.loads(s) for s in result.splitlines()]
        from collections import Counter
        counts=Counter(k for k,args in rows)
        assert counts["case"]==counts["end"]==7 and counts["xcodebuild"]==2*counts["bun"]
        sources=[(Path(tmp)/f"input-{i}.contract").read_bytes() for i in range(counts["product"])]
        (work/"journeys.jsonl").write_text(result)
        (work/"contracts.json").write_text(json.dumps([sha256(x).hexdigest() for x in sources],indent=2)+"\n")
        print(counts,len(set(sources)),"distinct sources")


if __name__=="__main__":
    harvest()
