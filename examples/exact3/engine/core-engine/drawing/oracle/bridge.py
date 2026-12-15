"""Repeat the private state traces through the generated native ABI."""
import os
from pathlib import Path


def replay(work,abi,args,run):
    env=Path("vendor").resolve()
    os.environ["CE_DRAW_TRANSPORT"]=str(env/"plan/values/transport.rs")
    os.environ["CE_DRAW_COLUMNS"]=str(env/"engine/core-plan/bytecode/tables.rs")
    adapter=Path("oracle/adapter").resolve()
    for module,crate in [("drawing","draw_k"),("deps","draw_deps")]:
        lib=work/("lib"+crate+".rlib")
        run(["rustc","--edition=2021","--crate-type=rlib","--crate-name",crate,abi/(module+".rs"),
             "-L",abi,"-lstatic="+module,"-o",lib])
        args=[*args,"--extern",f"{crate}={lib}"]
    # Map the private ready set and Option<&str> to the K owner's name handles.
    resource=Path("oracle/resources.rs").read_text()
    resource=resource.replace("None => 0","0 => 0")
    for name in ("a","b"):
        resource=resource.replace(f'Some("{name}") =>',f'x if x==owner.id("{name}") =>')
        resource=resource.replace(f'ready.contains("{name}")',f'ready.contains(&owner.id("{name}"))')
    resource=resource.replace("std::mem::take(&mut owner.ready)","owner.drain()")
    resource=resource.replace("(0, None)","(0, 0)").replace("block.is_some()","block!=0")
    cases=Path("oracle/records.rs").read_text().replace("std::mem::take(&mut resources.ready)","resources.drain()")
    parts=[Path("oracle/capture.rs").read_text().split("fn constructors(")[0],
           "mod draw_resources {"+(adapter/"resources.rs").read_text().replace("    fn id(","    pub(super) fn id(")+"}",
           f'#[path="{adapter}/records.rs"] mod draw_records;',resource,cases,
           "fn main() {resource_cases(); probes(); record_cases();}"]
    driver=work/"bridge.rs"
    driver.write_text("\n".join(parts))
    run([*args,driver,"-o",work/"bridge"])
    actual=run([work/"bridge"])
    lines=Path("oracle/vectors.txt").read_text().splitlines()
    expected=[r for r in lines if r.startswith("resource ")]
    expected+=Path("oracle/probes.txt").read_text().splitlines()
    expected+=[r for r in lines if r.split()[0] not in ("select","new","clock","flight","whole","resource")]
    (work/"bridge.txt").write_text(actual)
    assert actual.splitlines()==expected, "See bridge.txt"
    return dict(command="rustc bridge.rs + native archives, run bridge",rows=len(expected))
