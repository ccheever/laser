"""Link the original geometry test and detect an adapter returning the Rust answer."""
import os, subprocess
from pathlib import Path

def integration(work, tests, args, run):
    line=(tests/"typography/line_height.rs").read_text()
    case=line[line.index("#[test]"):line.index("fn line_fixture")]
    ref=Path("oracle/reference.rs").read_text()
    common=ref[ref.index("fn exact("):ref.index("fn mask(")]
    original=(work/"reference.inc").read_text().split("fn harvested_geometry")[0]
    wrapper=Path("oracle/adapter/geometry.rs").read_text()
    results=[]
    for bypass in (False, True):
        bindings=(work/"abi/typography.rs").read_text()
        call="LaserError::from_status(st)?;"
        assert call in bindings
        bindings=bindings.replace(call,call+' eprintln!("geometry K returned");')
        program='use serde_json::{json,Value};\nmod k {\n'+bindings+'}\n'+common+case
        program+=original if bypass else wrapper
        (work/"adapted.rs").write_text(program)
        run(args+["--test","adapted.rs","-L",".","-lstatic=typography","-o","adapted"])
        out=run(["./adapted","--nocapture"],both=True)
        assert "1 passed" in out
        calls=out.count("geometry K returned")
        assert (calls==6) if not bypass else (calls==0)
        results.append(calls)
    return dict(command="rustc --test adapted.rs -L . -lstatic=typography; ./adapted --nocapture",
                original_test=case.split("fn ")[1].split("(")[0],calls=results[0],bypass_calls=results[1],
                entries=1,refused=int(results[1]!=results[0]))
