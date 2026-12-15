"""Run the provider's pinned corpus on the loader plan admission path."""
from pathlib import Path
import json
import os
import re
import subprocess
from rust import artifacts,build_rs

d=Path(os.environ["TMPDIR"])
text=Path("vendor/plan/codec/oracle/generated.rs").read_text()
corpus=text[text.index("fn string("):text.index("fn table(")]
count=re.search(r"const N: u32 = .*?;",text)[0]
(d/"corpus.inc").write_text(count+"\n"+corpus)
deps=artifacts(Path(os.environ["RUST_TREE"]),"exact_plan")
binary=build_rs("plan_inputs",deps,"-L",f"native={d}","-lstatic=loader","-lstatic=provider")
result=json.loads(subprocess.check_output([binary]))
result["seed"]=int(re.search(r"let mut state = (0x[\da-f_]+)u64;",corpus)[1].rstrip("_"),16)
assert result["cases"]>=1_000_000 and 0<result["accepted"]<result["admitted_prefixes"]<result["cases"]
print("Generated EXPL differential",result)
(d/"plan_inputs.json").write_text(json.dumps(result,indent=2)+"\n")
binary=build_rs("launch_inputs",deps,"-L",f"native={d}","-lstatic=loader","-lstatic=provider")
launch=json.loads(subprocess.check_output([binary]))
for total,accepted in [("documents","readonly"),("programs","accepted"),("guards","nonempty"),("pages","valid")]:
    assert launch[total]>=1_000_000 and 0<launch[accepted]<launch[total]
print("Generated launch differential",launch)
if (d/"evidence.json").exists():
    path=d/"evidence.json"
    evidence=json.loads(path.read_text())
    evidence["rung2"]["plan_inputs"]={"command":"python3 oracle/plan_inputs.py",**result}
    evidence["rung2"]["launch_inputs"]={"command":"python3 oracle/plan_inputs.py",**launch}
    path.write_text(json.dumps(evidence,indent=2)+"\n")
