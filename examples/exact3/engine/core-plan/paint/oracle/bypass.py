"""Re-link the vector harvester with the actual adapter, then bypass one ABI at a time."""
from collections import Counter
import json, os, re, resource, shutil, subprocess
from pathlib import Path
from integrate import install


# Required callers of exports used in several places. Each occurrence
# must be reached, including both registration paths and the two handle
# transitions in each of new and drop. Do not infer this contract from
# the adapter under test: a deleted invocation must still be required.
SHARED = {
    "cp_baked_scalar_clear": ("scalar_clear", "needs_table", "region_value", "collect"),
    "cp_paint_lifetime": ("new", "new", "drop", "drop"),
    "cp_paint_register": ("prepare", "prepare"),
}


def verify_callers(src, sites):
    callers={}
    for site in sites:
        name,location=site.split("@")
        file,line,_=location.split(":")
        # Resolve the location recorded by Rust's track_caller against
        # the actual scratch module. Edits can move source lines freely.
        lines=(src/"engine/core-plan/src"/file).read_text().splitlines()
        methods=re.findall(r"\bfn (\w+)", "\n".join(lines[:int(line)]))
        callers[site]=methods[-1]
    for name,expected in SHARED.items():
        seen=Counter(fn for site,fn in callers.items() if site.startswith(name+"@"))
        if seen!=Counter(expected):
            raise ValueError(f"{name} missing or unexpected call sites: expected {expected}, reached {seen}")
    return callers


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
        # Skip before evaluation. For status-returning functions inject
        # rejection, since zero is the success code. For window queries
        # inject a present generation instead of the observed absence.
        refusal={"cp_paint_choices","cp_paint_register","cp_paint_bind","cp_paint_publish_host_style",
                 "cp_paint_retain","cp_paint_resolve","cp_paint_lifetime","cp_paint_intern_binding",
                 "cp_paint_regional_choice","cp_paint_publish_inline_translate","cp_reader_paint",
                 "cp_baked_prepare","cp_baked_prepare_with","cp_baked_prepare_guarded",
                 "cp_anim_list_new","cp_shadow_list_new","cp_paint_apply"}
        value="1" if name in refusal else "Default::default()"
        if name in {"cp_reader_list_generation","cp_reader_list_total_count"}: value="1u64<<32"
        if name in {"cp_baked_finish","cp_paint_inline_binding"}: value="u32::MAX"
        return ('#[track_caller]\n'+signature+"""
    let site = {
        let at = std::panic::Location::caller();
        let file = std::path::Path::new(at.file()).file_name().unwrap().to_str().unwrap();
        format!("NAME@{}:{}:{}", file, at.line(), at.column())
    };
    if let Ok(skip) = std::env::var("CP_SKIP") {
        if skip == "NAME" || skip == site { return Ok(VALUE); }
    }""".replace("NAME",name).replace("VALUE",value)+body+'\n    eprintln!("K {site}");')
    bindings=(work/"abi/paint.rs").read_text()
    source,n=re.subn(r'(pub fn (cp_\w+)\([^\n]*\) -> Result<\w+, LaserError> \{)(.*?LaserError::from_status\(st\)\?;)',instrument,bindings,flags=re.S)
    assert n==bindings.count("pub fn cp_") and n>0
    (out/"paint_ffi.rs").write_text(source)
    lib=out/"libexact_core_plan.rlib"
    deps=flags[3:]
    for dep in ["exact_core_data","exact_core_regions","exact_num","exact_schema","exact_motion","exact_scene"]:
        path=[f for f in paths if f.name.startswith(f"lib{dep}-")][-1]
        deps+=["--extern",f"{dep}={path}"]
    def build(tree,adapted):
        main=tree/"engine/core-plan/src/paint.rs"
        with main.open("a") as out_file:
            out_file.write('\npub mod audit {\n'+Path('oracle/private.rs').read_text()+'\n}\n')
        lib=tree/"libexact_core_plan.rlib"
        cfg=["--cfg","cp_adapter"] if adapted else []
        run(2,"env",f"OUT_DIR={out}","rustc","--edition=2021","-Cpanic=abort","-Cdebug-assertions=no",
            "--crate-type=rlib","--crate-name=exact_core_plan","-Cmetadata=cp_overlay",*cfg,*deps,
            tree/"engine/core-plan/src/lib.rs","-o",lib)
        run(2,"rustc","--edition=2021","-O","--cfg","paint_probe",*flags[:2],f"exact_core_plan={lib}",*flags[3:],
            root/"oracle/main.rs","-L","abi","-lstatic=cppaint","-o","adapter_vectors" if adapted else "stock_vectors")
    stock=out/"stock"
    for rel in ["engine/core-plan", "modules/packages/clipboard/src"]:
        shutil.copytree(rust/rel,stock/rel)
    build(stock,False)
    expected=run(2,"./stock_vectors")
    assert expected.endswith(vectors) and len(expected)>len(vectors)
    (out/"expected.tsv").write_text(expected)
    build(src,True)
    def harvest(skip):
        proc=subprocess.run(["./adapter_vectors"],cwd=work,env=dict(os.environ,CP_SKIP=skip),
                            capture_output=True,text=True,timeout=20,
                            preexec_fn=lambda:resource.setrlimit(resource.RLIMIT_CORE,(0,0)))
        trace=Counter(re.findall(r"^K (cp_\w+@\w+\.rs:\d+:\d+)$",proc.stderr,re.M))
        return proc,trace
    normal,sites=harvest("")
    calls=Counter()
    for site,count in sites.items():
        calls[site.split("@")[0]]+=count
    if normal.returncode or normal.stdout!=expected:
        (out/"observed.tsv").write_text(normal.stdout)
        raise ValueError("adapter vector differential "+normal.stderr[-500:])
    required=set(re.findall(r"^pub fn (cp_\w+)\(",bindings,re.M))
    assert len(required)==n
    print("Adapter calls",calls,flush=True)
    if required-calls.keys():
        raise ValueError(f"unexercised adapter entries {required-calls.keys()}")
    callers=verify_callers(src,sites)
    evidence.append(dict(command="./adapter_vectors",exit=0,vectors=len(vectors.splitlines()),
                         private=len(normal.stdout.splitlines())-len(vectors.splitlines()),
                         calls=calls,sites={site:dict(caller=callers[site],calls=sites[site]) for site in sorted(sites)}))
    # Keep the whole-export faults. A single caller of an export is
    # already isolated by that test. For a shared export, bypass just
    # one source location while its other callers still execute K.
    multiplicity=Counter(site.split("@")[0] for site in sites)
    shared=[site for site in sites if multiplicity[site.split("@")[0]]>1]
    for target in sorted(calls)+sorted(shared):
        proc,trace=harvest(target)
        if any(s==target or s.split("@")[0]==target for s in trace):
            raise ValueError("skip still called K "+target)
        if not proc.returncode and proc.stdout==expected:
            raise ValueError("undetected bypass "+target)
        reason="abort" if proc.returncode else "vectors"
        evidence.append(dict(command=f"CP_SKIP={target} ./adapter_vectors",exit=proc.returncode,
                             refused=True,detected_by=reason,scope="caller" if "@" in target else "export"))
