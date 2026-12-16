"""Compile the declared Game Data transforms and default writers from Core."""
from pathlib import Path
import os

tests = Path(os.environ["RUST_TREE"])/"game/core/tests"
evolution = (tests/"save_evolution_017.rs").read_text()
fields = (tests/"input_current.rs").read_text()
out = [fields[fields.index('#[derive('):fields.index('#[derive(Clone, Default)]')]]
for part, end in [("mod s1_v2 {", "components!"), ("mod s2_v2 {", "components!"),
                  ("mod s3_chain {", "pub mod v1 {"),
                  ('#[data(name = "llp1183_017.Inner", retired', '#[data(name = "llp1183_017.Outer")]')]:
    start = evolution.index(part)
    if "Inner" in part:
        a = evolution.rindex("#[derive(", 0, start)
        b = evolution.rindex("#[derive(", start, evolution.index(end,start))
    else:
        a = evolution.index("#[derive(", start)
        b = evolution.index(end, a)
    out.append(evolution[a:b])
def body(src, sig):
    a=src.index(sig)
    return src[a:src.index(")]",a)+1]
ops=[body(fields,"data::migrate::<Fields, Fields>"),
     body(evolution,"migrate::<SpeedV1, SpeedV2>"),
     body(evolution,"migrate::<SpeedV2, SpeedV3>")]
out.append("fn operations() -> [Migration; 5] { [migrate::<u32,u64>(|n|Some(n.into())), migrate::<u64,u32>(|n|n.try_into().ok()), "+", ".join(ops)+"] }")
Path("stepbind_def.rs").write_text("\n".join(out))
