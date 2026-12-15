from importlib.util import module_from_spec,spec_from_file_location
from pathlib import Path

projections=("terrain","broad","bodies","geometry","mesh","convex")
faults={"axis_grant":None,"reserve":None,"carry":"Ok(())","at_time":"Ok((b[i],V::ZERO,0.))","plane_time":"0.","turning_advance":"Ok(0.)",
        "tag":"0","is_clear":"false","mark_clear":"()","touch":"()","invalidate_all":"()"}

def install(src,skip=False):
    spec=spec_from_file_location("terrain_provider","terrain/oracle/project.py")
    provider=module_from_spec(spec)
    spec.loader.exec_module(provider)
    provider.install(src)
    p=src/"body.rs"
    s=p.read_text()
    for name in ("kt","kq","accept"):
        s=s.replace("fn "+name+"(","pub(super) fn "+name+"(")
    p.write_text(s)
    def adapter(name):
        data=Path(__file__).with_name("adapter").joinpath(name+".rs").read_text()
        if skip:
            for label,reply in faults.items():
                if reply is None:continue
                marker="fn "+label+"("
                if marker not in data:continue
                at=data.index("{",data.index(marker))+1
                data=data[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+label+'"){return '+reply+';}'+data[at:]
        return data
    p=src/"ccd/trajectory.rs"
    s=p.read_text()
    p.write_text(adapter("trajectory")+"\n"+s[s.index("/// A changing closest"):s.index("/// Per-substep cache")]+s[s.index("/// The time the sweep certifies"):])
    p=src/"ccd/search.rs"
    s=p.read_text()
    replacement=adapter("search")
    if "pub(super) fn plane_time(" in s:
        replacement=replacement.replace("fn plane_time(","pub(super) fn plane_time(")
    s="use super::*;\n"+replacement+s[s.index("#[allow(clippy::too_many_arguments)]"):]
    a=s.index("        let reserve = |")
    b=s.index("        #[cfg(test)]\n        let mut visits",a)
    p.write_text(s[:a]+grant_code(skip)+s[b:])

def grant_code(skip):
    code=Path(__file__).with_name("adapter").joinpath("grant.rs").read_text()
    if skip:
        code=code.replace("let exact=if region", 'if std::env::var("P3_FAULT").as_deref()==Ok("axis_grant"){return None;}let exact=if region')
        code=code.replace("|n:V,rest:f32|ks::", '|n:V,rest:f32|if std::env::var("P3_FAULT").as_deref()==Ok("reserve"){0.}else{ks::').replace("rest,prescribed).unwrap();","rest,prescribed).unwrap()};")
    return code

suites=[
    ("unit","3d",["--lib","--","--include-ignored","--test-threads=1","tunnel_tests::","sweep_families::","progress_shapes::"]),
    ("sweeps","3d",["--test","sweep","--test","free_and_swept","--","--include-ignored","--test-threads=1"]),
    ("stock-sweeps","3d",["--test","sweep","--test","free_and_swept","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]


# Each ignored family needs its own range. Passing one union to all six
# indexes past the final entry in the smaller families.
suite_env={}
def sweep_products():
    import csv,os
    table=Path(os.environ["RUST_TREE"])/"game/physics/core/tests/sweep/families.csv"
    families={"contact_product","touching_product","incident_product","coordinate_endpoints",
              "successive_carriers","parallel_corridors"}
    for r in csv.DictReader(table.open()):
        family=r["family"]
        if r["tier"]!="3" or family not in families:continue
        suite_env[family]={"SWEEP_CASES":",".join(map(str,range(int(r["cases"]))))}
        suites.append((family,"3d",["--lib","--","--ignored","--exact","sweep_families::generated::"+family]))
    assert set(suite_env)==families
sweep_products()
suite_env["unit"]={"SWEEP_CASES":"0,1,2,3,4,5,6,7"}
