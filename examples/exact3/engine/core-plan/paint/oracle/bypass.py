"""Re-link the vector harvester with the actual adapter, then bypass one ABI at a time."""
from collections import Counter
import json, os, re, resource, shutil, subprocess
from pathlib import Path
from integrate import install


def probe(root, work, rust, log, paths, flags, vectors, run, evidence):
    out=work/"probe"
    src=out/"adapted"
    for rel in ["engine/core-plan", "modules/packages/clipboard/src"]:
        shutil.copytree(rust/rel,src/rel)
    install(src,work/"abi")
    for line in log.splitlines():
        if line.startswith("{") and (row:=json.loads(line)).get("out_dir"):
            generated=Path(row["out_dir"])
            if all((generated/name).is_file() for name in ("catalog.rs","admission.rs")):
                for name in ("catalog.rs","admission.rs"):
                    shutil.copy(generated/name,out)
                break
    else:
        raise ValueError("Cargo did not report core-plan build script products")

    def instrument(m):
        signature,name,body=m.groups()
        return (signature+'\n    if std::env::var("CP_SKIP").as_deref()==Ok("'+name+'") '
                '{return Ok(Default::default());}'+body+'\n    eprintln!("K '+name+'");')
    bindings=(work/"abi/paint.rs").read_text()
    source,n=re.subn(r'(pub fn (cp_\w+)\([^\n]*\) -> Result<\w+, LaserError> \{)(.*?LaserError::from_status\(st\)\?;)',instrument,bindings,flags=re.S)
    assert n==bindings.count("pub fn cp_") and n>0
    (out/"paint_ffi.rs").write_text(source)
    lib=out/"libexact_core_plan.rlib"
    deps=flags[3:]
    for dep in ["exact_core_data","exact_core_regions","exact_num","exact_schema","exact_motion","exact_scene"]:
        path=[f for f in paths if f.name.startswith(f"lib{dep}-")][-1]
        deps+=["--extern",f"{dep}={path}"]
    run(2,"env",f"OUT_DIR={out}","rustc","--edition=2021","-Cpanic=abort","-Cdebug-assertions=no",
        "--crate-type=rlib","--crate-name=exact_core_plan","-Cmetadata=cp_overlay",*deps,
        src/"engine/core-plan/src/lib.rs","-o",lib)
    run(2,"rustc","--edition=2021","-O",*flags[:2],f"exact_core_plan={lib}",*flags[3:],
        root/"oracle/main.rs","-L","abi","-lstatic=cppaint","-o","adapter_vectors")
    def harvest(skip):
        proc=subprocess.run(["./adapter_vectors"],cwd=work,env=dict(os.environ,CP_SKIP=skip),
                            capture_output=True,text=True,timeout=20,
                            preexec_fn=lambda:resource.setrlimit(resource.RLIMIT_CORE,(0,0)))
        trace=Counter(re.findall(r"^K (cp_\w+)$",proc.stderr,re.M))
        return proc,trace
    normal,calls=harvest("")
    if normal.returncode or normal.stdout!=vectors:
        (out/"observed.tsv").write_text(normal.stdout)
        raise ValueError("adapter vector differential "+normal.stderr[-500:])
    required=set("""cp_field cp_paint_field_supports_open_scalar cp_press_opacity_active cp_press_scale_active
        cp_anim_list_new cp_anim_list_entries cp_anim_list_is_exit cp_anim_list_equal
        cp_shadow_list_new cp_shadow_list_layers cp_shadow_list_equal cp_paint_op cp_paint_inputs_symbol
        cp_paint_indexed cp_paint_op_equal cp_paint_lifetime cp_paint_text_find cp_paint_text cp_baked_scalar_kind
        cp_paint_link_step cp_paint_prepare cp_baked_request cp_baked_prepare_with
        cp_baked_scalar_clear cp_baked_needs_table cp_baked_get cp_baked_mounts_any cp_paint_retain""".split())
    print("Adapter calls",calls,flush=True)
    if required-calls.keys():
        raise ValueError(f"unexercised adapter entries {required-calls.keys()}")
    evidence.append(dict(command="./adapter_vectors",exit=0,vectors=len(normal.stdout.splitlines()),calls=calls))
    for name in sorted(calls):
        proc,trace=harvest(name)
        if trace[name] or (not proc.returncode and proc.stdout==vectors and trace==calls):
            raise ValueError("undetected bypass "+name)
        reason="abort" if proc.returncode else "vectors" if proc.stdout!=vectors else "trace"
        evidence.append(dict(command=f"CP_SKIP={name} ./adapter_vectors",exit=proc.returncode,
                             refused=True,detected_by=reason))
