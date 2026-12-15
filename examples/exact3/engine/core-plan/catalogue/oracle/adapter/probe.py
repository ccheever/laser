"""Re-harvest through the actual adapter with one ABI binding disabled at a time."""
from pathlib import Path
import os,re,subprocess
from .prepare import prepare


def probe(work,tree,run,args,expected,evidence):
    dest=prepare(work,tree,run)
    out=work/"adapter-harvest"
    out.mkdir(exist_ok=True)
    (out/"constants.rs").write_text(run(2,"./constants","0","false","false","false"))
    src=(work/"harvest.rs").read_text().replace(str(tree/"engine/core-plan/src"),str(dest/"engine/core-plan/src"))
    src=src.replace("exact_core_plan::vocab::","vocab::")
    src=src.replace(" in UNREAD.iter()", " in UNREAD_DETAIL.iter()")
    src=src.replace("    words();",'''    words();
    let mut plan = Plan::default();
    plan.data.to_mut().push(1);
    assert_eq!(catalog::section_counts(&plan)[62], ("pool.data",1));
    let expected = catalog::SUPPORT.iter().map(|p| p.0).chain(catalog::UNREAD.iter().copied());
    assert!(support::keys().take(1024).eq(expected));''')
    src=src.replace("            let original = vocab::f64_fract_is_zero(x);",'''            let original = vocab::f64_fract_is_zero(x);
            assert_eq!(original,z);
            assert_eq!(normalize(vocab::f64_round(x)),r);
            assert_eq!(normalize(vocab::f64_ceil(x)),c);''')
    # The bindings below are a disposable copy. The integrated library
    # and the generated adapter sources remain untouched.
    abi=(work/"abi/catalogue.rs").read_text()
    modules=[(dest/"engine/core-plan/src"/(f+".rs")).read_text() for f in ["catalog","support","vocab","rows","terminal"]]
    entries=sorted(set(re.findall(r"k::(cp_\w+)\(","\n".join(modules)))-{"cp_catalogue_native_reader"})
    def guard(match):
        name=match[1]
        if name not in entries: return match[0]
        return match[0]+f'\n    if std::env::var("CP_SKIP").as_deref()==Ok("{name}") {{return Ok(Default::default());}}'
    abi=re.sub(r'^pub fn (cp_\w+)\(.*?\) -> Result<.*?, LaserError> \{',guard,abi,flags=re.M)
    assert abi.count("CP_SKIP")==len(entries)
    (out/"instrumented.rs").write_text(abi)
    (work/"adapter_harvest.rs").write_text(src+'\n#[path="adapter-harvest/instrumented.rs"] mod k;\n')
    env=dict(os.environ,OUT_DIR=str(out))
    run(2,"rustc","--edition=2021","--cfg","test",*args,"adapter_harvest.rs","-L","abi","-lstatic=catalogue","-o","adapter_harvest",env=env)
    actual=run(2,"./adapter_harvest")
    assert actual==expected, next(((a,b) for a,b in zip(actual.splitlines(),expected.splitlines()) if a!=b),(len(actual),len(expected)))
    refused={}
    for entry in entries:
        result=subprocess.run(["./adapter_harvest"],cwd=work,env=dict(env,CP_SKIP=entry),
            text=True,capture_output=True,timeout=60)
        if result.returncode==0 and result.stdout==expected:
            raise RuntimeError(f"adapter bypass survived: {entry}")
        refused[entry]=result.returncode or "different output"
    evidence["rungs"]["2"].append(dict(command="CP_SKIP=<binding> ./adapter_harvest",exit=0,
        vectors=len(expected.splitlines()),refused=refused,seeded=len(entries)))
    print("Adapter bypasses refused",len(entries),flush=True)
