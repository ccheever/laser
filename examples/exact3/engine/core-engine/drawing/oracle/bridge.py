"""Repeat the private state traces through the generated native ABI."""
import os
import subprocess
import re
from pathlib import Path


def input_loans(source):
    # The stock constructors feed the adapter's transient tuple.
    import re
    source=source.replace("DrawRecords, SurfaceInputs","DrawRecords, InputLoan")
    source,count=re.subn(r"let inputs = SurfaceInputs \{([^}]+)\};",
        lambda m:"let inputs:InputLoan = ("+re.sub(r"(?m)^( +)(?:node|name|names|values): ",r"\1",m[1])+");",source)
    assert count==1
    return source


def bindings(work,abi,args,run,probe):
    suffix="" if probe else "_timed"
    for module,crate in [("drawing","draw_k"),("deps","draw_deps")]:
        lib=work/("lib"+crate+suffix+".rlib")
        from owners import extras
        from adapter.probe import fault,alterations
        modules=extras() if module=="drawing" else []
        src=(abi/(module+".rs")).read_text()
        for extra in modules:
            src+='\npub mod '+extra+' {\n'+(abi/(extra+'.rs')).read_text()+'\n}\n'
        binding=work/(crate+suffix+".rs")
        binding.write_text(fault(alterations(src)) if probe else src)
        run(["rustc","--edition=2021","--crate-type=rlib","--crate-name",crate,binding,
             "-L",abi,*["-lstatic="+m for m in [module,*modules]],"-o",lib])
        args=[*args,"--extern",f"{crate}={lib}"]
    return args


def replay(work,abi,args,run):
    stock=args
    env=Path("vendor").resolve()
    os.environ["CE_DRAW_TRANSPORT"]=str(env/"plan/values/transport.rs")
    adapter=Path("oracle/adapter").resolve()
    from adapter.probe import requests,responses
    args=bindings(work,abi,stock,run,True)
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
           f'#[path="{adapter}/records.rs"] mod draw_records;',resource,input_loans(cases),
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
    original=Path(os.environ["RUST_TREE"])/"engine/core-engine/src"
    outputs=[]
    for label,flags,sources in [
        ("reference",stock,[f'#[path="{original}/draw_{m}.rs"] mod draw_{m};' for m in ("records","resources")]),
        ("ported",args,parts[1:3]),
    ]:
        program=work/(label+".rs")
        exe=work/label
        generated=Path("oracle/generated.rs").read_text()
        if label=="ported":
            generated=input_loans(generated).replace("r.seed_scan = true","r.seed()").replace("r.counts,", "r.counts(),").replace("r.visits,", "r.visits(),")
        program.write_text("\n".join([parts[0],*sources,cases.split("fn record_cases")[0],
            generated,"fn main(){generated();}"]))
        run([*flags,program,"-o",exe])
        outputs.append(run([exe]))
        (work/(label+".stdout")).write_text(outputs[-1])
    assert outputs[0]==outputs[1],"compare reference.stdout and ported.stdout"
    assert len(outputs[0].splitlines())==576
    rejected=["save_failure","failure_kind","surface_match","surface_save","reg_find","reg_seed","reg_appearance","reg_repaint","reg_counters","reg_deliver","reg_mounting","reg_init","reg_observe","reg_layout","reg_next","reg_take","reg_finish","reg_row","reg_publish","append","read_part","extent","set_gradients","get_gradients","discard","describe","ce_drawing_values","canvas_index"]
    for entry in rejected:
        p=subprocess.run([exe],capture_output=True,env=dict(os.environ,CE_DRAW_SKIP=entry),timeout=30,text=True)
        assert p.returncode!=0 or p.stdout!=outputs[0],entry
    for entry in ["reg_transfer","reg_retirements","reg_remove","reg_wake","reg_resources","reg_room","reg_check","reg_ready"]:
        p=subprocess.run([work/"bridge"],capture_output=True,env=dict(os.environ,CE_DRAW_SKIP=entry),timeout=30,text=True)
        assert p.returncode!=0 or p.stdout!=actual,entry
        rejected.append(entry)
    plan=resource.split("let source = ",1)[1].split(";",1)[0]
    def generator(name,flags=args):
        program=work/(name+".rs")
        program.write_text("\n".join([parts[1],f'#[path="{original}/draw_resources.rs"] mod original;',
            "const SOURCE:&str="+plan+";",Path("oracle",name+".rs").read_text()]))
        run([*flags,"-O",program,"-o",work/name])
        return work/name
    timed=bindings(work,abi,stock,run,False)
    growth=run([generator("growth",timed)])
    lists,malformed=map(int,run([generator("lists",timed)]).split())
    assert lists==1000000 and 0<malformed<lists
    (work/"growth.csv").write_text(growth)
    assert len(growth.splitlines())==5
    edges,edge_blocks,edge_wakes=map(int,run([generator("edges")]).split())
    assert edges==1000000
    names,blocked=map(int,run([generator("names")]).split())
    assert names==1000000
    exe=generator("stream")
    checked,settles,wakes=map(int,run([exe]).split())
    assert checked==1000000
    entries=re.findall(r"pub fn r#(\w+)\(",(abi/"ledger.rs").read_text())
    entries+=re.findall(r"(?:k|draw_deps)::(\w+)\(",(adapter/"resources.rs").read_text())
    assert set(entries)==set(requests)|set(responses),entries
    changed=[]
    for entry in entries:
        p=subprocess.run([exe],capture_output=True,env=dict(os.environ,CE_DRAW_SKIP=entry),timeout=30,text=True)
        assert p.returncode!=0 and "panicked" in p.stderr,entry
        rejected.append(entry)
        variants=["stamp","block","reads"] if entry=="inspect" else [entry]
        for variant in variants:
            env=dict(os.environ,CE_DRAW_ALTER=variant)
            # If the adapter ignores the K answer and returns a Rust shadow,
            # the differential stays green and this assertion fails.
            p=subprocess.run([exe],capture_output=True,env=env,timeout=120,text=True)
            assert p.returncode!=0 and "panicked" in p.stderr,variant
            changed.append(variant)
    # Reproduce F1 only in scratch. Consume every K call but substitute
    # the exact Rust answer. The stamp/block probes must flag this mutant.
    src=(work/"stream.rs").read_text()
    assert src.count("port.status(drawer)")==1
    src=src.replace("port.status(drawer)",
        "{ let _=port.status(drawer); (stamp, block.map_or(0, |s| port.id(s))) }")
    path=work/"shadow.rs"
    path.write_text(src.replace("0..2500","0..3"))
    run([*args,"-O",path,"-o",work/"shadow"])
    for variant in ["stamp","block"]:
        shadow=subprocess.run([work/"shadow"],capture_output=True,timeout=30,
                              env=dict(os.environ,CE_DRAW_ALTER=variant))
        assert shadow.returncode==0,shadow.stderr
    return dict(canvas_lists=lists,malformed=malformed,shadow_detected=["stamp","block"],paged_steps=edges,paged_blocks=edge_blocks,paged_wakes=edge_wakes,growth_cases=len(growth.splitlines())-1,resource_entries=entries,alterations_refused=changed,resource_plans=names,matched_blocks=blocked,resource_steps=checked,settles=settles,wakes=wakes,generated=len(outputs[0].splitlines()),rejected=rejected,command="rustc bridge.rs + native archives, run bridge",rows=len(expected))
