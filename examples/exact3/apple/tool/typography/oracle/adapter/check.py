"""Verify both invocation and result consumption for each local adapter entry."""
from pathlib import Path
import re, subprocess

def integration(work, tests, args, run):
    line=(tests/"typography/line_height.rs").read_text()
    case=line[line.index("#[test]"):line.index("fn line_fixture")]
    ref=Path("oracle/reference.rs").read_text()
    common=ref[ref.index("fn exact("):ref.index("fn mask(")]
    original=(work/"reference.inc").read_text().split("fn harvested_geometry")[0]
    wrapper=Path("oracle/adapter/geometry.rs").read_text()
    entries=re.findall(r"^fn (\w+)\(",wrapper,re.M)
    assert entries==["geometry"]
    source=(work/"abi/typography.rs").read_text()
    start=source.index("pub fn at_typography_geometry(")
    end=source.index("    Ok(out_ret)",start)
    bindings=source[:end]+'    eprintln!("geometry K returned");\n'+source[end:]
    name=case.split("fn ")[1].split("(")[0]
    observed={}
    for variant in ("stock","adapter","skip","ignore","fault"):
        module=bindings
        if variant in ("ignore","fault"):
            module=module.replace('eprintln!("geometry K returned");',
                                  'eprintln!("geometry K returned"); out_ret ^= 1;')
        body=wrapper
        if variant in ("stock","skip"): body=original
        if variant=="ignore":
            body=original.replace("fn geometry(","fn fallback(")+wrapper.replace(
                "assert!(flags < 256);","return fallback(row);")
        program='use serde_json::{json,Value};\nmod k {\n'+module+'}\n'+common+case+body
        (work/"adapted.rs").write_text(program)
        run(args+["--test","adapted.rs","-L",".","-lstatic=typography","-o","adapted"])
        p=subprocess.run(["./adapted","--nocapture"],cwd=work,text=True,capture_output=True)
        log=p.stdout+p.stderr
        assert name in log and "running 1 test" in log,log[-500:]
        observed[variant]=dict(calls=log.count("geometry K returned"),exit=p.returncode)
        if variant=="fault":
            assert p.returncode and "1 failed" in log and "assertion failed" in log,log[-600:]
        else:
            assert p.returncode==0 and "1 passed" in log,log[-500:]
    calls=observed["adapter"]["calls"]
    assert calls>0 and observed["fault"]["calls"]>0
    # A correct wrapper must pass the untouched test, make a K call and
    # fail that test when the generated ABI's successful result is altered.
    refused={"skip":observed["skip"]["calls"]==0,
             "ignore":observed["ignore"]["calls"]==calls and observed["ignore"]["exit"]==0}
    assert all(refused.values())
    return dict(command="rustc --test adapted.rs -L . -lstatic=typography; ./adapted --nocapture",
                original_test=name,calls=calls,entries=len(entries),refused=sum(refused.values()),runs=observed)
