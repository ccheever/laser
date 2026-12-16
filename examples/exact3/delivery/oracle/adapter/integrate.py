import os,re,sys
from pathlib import Path
from overlay import install


def workspace_wrapper(work):
    # Cargo cannot see the extra --extern injected by a wrapper. It does
    # fingerprint the path of RUSTC_WORKSPACE_WRAPPER. Give each binding
    # and projection a distinct identity even if the build cache is shared.
    import hashlib,shutil
    key=hashlib.sha256((work/"libdelivery_k.rlib").read_bytes())
    for name in ("trust","delivery"):
        for path in sorted((work/"overlay"/name/"src").rglob("*.rs")):
            key.update(path.read_bytes())
    source=Path(__file__).with_name("wrapper.py")
    key.update(source.read_bytes())
    wrapper=work/("wrapper_"+key.hexdigest()+".py")
    shutil.copy(source,wrapper)
    return str(wrapper)


def boot_methods(work,boot):
    # Keep the five original methods and their closures intact.
    start=boot.index("enum BootStage {")
    parts=[boot[start:boot.index("\n}",start)+2],
           next(line for line in boot.splitlines() if line.startswith("const STABILITY_MS:")),
           "impl Delivery {"]
    for name in ("first_pixel","abnormal_exit","clean_exit","backgrounded","healthy"):
        start=boot.index("    pub fn mark_"+name+"(")
        parts.append(boot[start:boot.index("\n    }",start)+6])
    path=work/"boot_oracle.rs"
    path.write_text("\n".join(parts+["}"]))
    return str(path)


def tests(run,work,rust,modules):
    dst=work/"overlay"
    install(rust,dst)
    import sites
    rows=sites.inventory(dst)
    from hits import bindings,compare,MissingCall
    os.environ["TMPDIR"]=str(Path(os.environ["TMPDIR"]).resolve())
    # The outer suite is serial and captured. launch_work spawns libtest
    # with --nocapture and expects work_ns= at column zero. Serial child
    # libtest prefixes that line with its test name, so set the thread
    # count on the parent command line and let children use parallel output.
    baseline=run("cargo","test","--offline","--locked","-p","exact-delivery","-p","exact-apple-delivery",
               "--","--test-threads=1",env=dict(os.environ,RUST_TEST_THREADS="3"),cwd=rust)
    (work/"baseline.log").write_text(baseline)
    callers=work/"sites"
    callers.mkdir(exist_ok=True)
    for old in callers.iterdir(): old.unlink()
    hits=work/"hits"
    hits.mkdir(exist_ok=True)
    for old in hits.iterdir():
        old.unlink()
    # Negative control. A complete stock run with no K at all must be rejected.
    try:
        compare(work,rust,baseline,baseline)
    except MissingCall:
        print("stock substitution rejected",flush=True)
    else:
        raise AssertionError("stock substitution accepted")
    code=bindings(work,modules)
    src=work/"delivery_k.rs"
    src.write_text(code)
    run("rustc","--edition=2021","--crate-type=rlib","-Lnative="+str(work),src,
        "-o",work/"libdelivery_k.rlib",cwd=rust)
    import json
    # Harvest the two private reference bodies verbatim, omitting file setup.
    lib=(rust/"delivery/src/lib.rs").read_text()
    boot=(rust/"delivery/src/boot.rs").read_text()
    start=lib.index("fn check_asset_path(")
    flag=boot.index("Ok((bytes[..8] == id.0.to_le_bytes())")
    path=work/"private_oracle.rs"
    path.write_text(lib[start:lib.index("\n}",start)+2]+
        "\nfn marker(bytes:[u8;17], id:BootId)->Result<Option<Option<u64>>> {\n"+
        boot[flag:boot.index("\n    }",flag)]+"\n}\n")
    # Exercise the actual admission adapter including refusal rendering.
    source=Path(__file__).parent
    evolution=(source/"evolution.rs").read_text()
    packet=(source/"evolution_packet.rs").read_text()
    with path.open("a") as out:
        out.write((work/"max_boot.rs").read_text().split("mod record {")[0])
        out.write((work/"store_types.rs").read_text())
        out.write((work/"digest_name.rs").read_text()+"\n")
        out.write("mod admission { use exact_delivery::{PlanFormatContract,PlanTableRequirements};\n")
        out.write((source/"packet.rs").read_text())
        out.write(packet[packet.index("fn contract("):])
        out.write(evolution[evolution.index("pub fn check_plan_format_contract"):evolution.index("fn verdict(")])
        out.write("}\n")
    host=(rust/"delivery/src/host.rs").read_text()
    inputs=work/"host_oracle.rs"
    inputs.write_text("impl Reference {\n"+host[host.index("    pub fn launch_json("):host.index("    /// Formats `stage_metadata_json`")]+"}\n"+"impl Candidate {\n"+(source/"input.rs").read_text()+"}\n")
    record=(rust/"delivery/src/record.rs").read_text()
    release=work/"release_oracle.rs"
    start=record.index("pub(crate) struct Release {")
    release.write_text("#[derive(Clone,Copy,Eq,PartialEq)]\n"+"\n".join(line for line in record[start:record.index("\n}",start)+2].splitlines() if not line.lstrip().startswith("#[serde")))
    evo_adapter=work/"evo_adapter.rs"
    evo_adapter.write_text(evolution[evolution.index("fn verdict("):])
    queue=work/"queue_adapter.rs"
    queue.write_text((source/"faults.rs").read_text().split("pub fn symbolicate")[0].replace("crate::","stock::"))
    probe=work/"generated"
    run("rustc","--edition=2021","-Cpanic=abort","-Copt-level=3",
        "-Ldependency="+str(work/"deps"),"-Lnative="+str(work),
        "--extern","exact_delivery="+str(work.parent/"release/libexact_delivery.rlib"),
        "--extern","delivery_k="+str(work/"libdelivery_k.rlib"),
        *[arg for dep in ("serde","serde_json") for arg in ("--extern",dep+"="+str(next((work/"deps").glob("lib"+dep+"-*.rlib"))))],
        Path(__file__).with_name("generated.rs"),"-o",probe,cwd=rust,env=dict(os.environ,PRIVATE_ORACLE=str(path),BOOT_ORACLE=boot_methods(work,boot),HOST_ORACLE=str(inputs),RELEASE_ORACLE=str(release),EVOLUTION_ADAPTER=str(evo_adapter),QUEUE_ADAPTER=str(queue)))
    scalars,escaped,indexes,counts,accepted,store_counts,boot_counts,configs,launch_counts,record_counts,evo_counts,queue_counts=map(json.loads,run(probe).splitlines())
    assert min(counts)>=1_000_000 and all(0<a<n for a,n in zip(accepted,counts[1:]))
    functions=("encode_hex","decode_hex","validate_origin_url","validate_telemetry_tag_key",
                        "check_asset_path","marker","directory_entry","check_plan_format_contract","digest_name","seek","identity","asset_lookup","unreferenced","path_windows","receipt_length")
    assert len(functions)==len(counts)==len(accepted)+2
    generated=dict(zip(functions,counts))
    accepted=dict(zip(list(generated)[1:-1],accepted))
    assert len(store_counts)==7 and min(store_counts)>=1_000_000
    generated.update(zip(("stage_repairs","missing_blobs","signed_stage","stage_header","trust_header","quarantine_name","release_equal"),store_counts))
    assert len(boot_counts)==7 and min(boot_counts)>=1_000_000
    generated.update(zip(("first_pixel","abnormal_exit","clean_exit","backgrounded","healthy","launch_name","launch_owner"),boot_counts))
    assert configs>=1_000_000
    generated["host_config"]=configs
    assert len(launch_counts)==3 and min(launch_counts)>=1_000_000
    generated.update(zip(("launch_json","launch_json_in","launch_bootstrap_assets_json"),launch_counts))
    assert len(record_counts)==2 and min(record_counts)>=1_000_000
    generated.update(zip(("match_recovery","restore_boot"),record_counts))
    assert len(evo_counts)==2 and min(evo_counts)>=1_000_000
    generated.update(zip(("beta_evolution","ga_evolution"),evo_counts))
    assert len(queue_counts)==2 and min(queue_counts)>=1_000_000
    generated.update(zip(("fault_records","telemetry_samples"),queue_counts))
    print("generated",generated,accepted,flush=True)
    env=dict(os.environ, DELIVERY_HITS=str(hits),DELIVERY_SITES=str(callers), RUSTC_WORKSPACE_WRAPPER=workspace_wrapper(work),
             CARGO_ENCODED_RUSTDOCFLAGS="\x1f".join([f"-Ldependency={work}","--extern",f"delivery_k={work}/libdelivery_k.rlib"]),
             DELIVERY_LIB=str(work),RUST_TEST_THREADS="3")
    result=run("cargo","test","--offline","--locked","-p","exact-delivery","-p","exact-apple-delivery",
               "--","--test-threads=1",env=env,cwd=dst)
    result+="\n"
    (work/"integrated.log").write_text(result)
    sums = re.findall(r"^test result: ok. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; 0 filtered out;",result,re.M)
    counts,rejected,dependent,external=compare(work,rust,baseline,result)
    from dependence import challenge
    bins=sites.binaries(run,dst,env)
    probes,seeks=challenge(run,work,env,workspace_wrapper,bins)
    interventions,bypasses=sites.challenge_sites(work,env,bins,rows)
    return dict(tests_by_file=counts,site_controls=interventions,adapter_seeks=seeks,site_bypasses=bypasses,reply_controls=probes,external_tests=external,dependent_calls=dependent,missing_entry_controls=rejected,passed=sum(int(a) for a,b in sums), ignored=sum(int(b) for a,b in sums),
                fixture_skips=counts["delivery/tests/clean_machine.rs"]["passed"] if not env.get("EXACT_CLEAN_MACHINE_VECTORS") else 0,
                generated=generated,accepted=accepted,unicode_scalars=scalars,debug_scalars=escaped,index_timings_ns=indexes,stock_substitution_rejected=True,overlay=True,crate_complete=False)


def build_journeys(run,work,rust,release=False):
    import shutil,json
    dst=work/"overlay"
    examples=dst/"delivery/examples"
    examples.mkdir(exist_ok=True)
    shutil.copy(Path(__file__).parent.parent/"journey.rs",examples/"journey.rs")
    for mode in ("hybrid","reference"):
        if mode=="reference":
            shutil.copytree(rust/"delivery/src",dst/"delivery/src",dirs_exist_ok=True)
            shutil.copytree(rust/"trust/src",dst/"trust/src",dirs_exist_ok=True)
        env=dict(os.environ)
        if release: env.update(CARGO_PROFILE_RELEASE_STRIP="none")
        if mode=="hybrid":
            env.update(RUSTC_WORKSPACE_WRAPPER=workspace_wrapper(work),
                       DELIVERY_LIB=str(work))
        log=run("cargo","build",*(["--release"] if release else []),"--offline","--locked","-p","exact-delivery","--example","journey",
                "--message-format=json",env=env,cwd=dst)
        exe=next(m["executable"] for m in map(json.loads,log.splitlines()) if m.get("executable"))
        shutil.copy(exe,work/mode)
        symbols=run("nm",work/mode)
        for entry in ("del_stage","trust_dispatch","trust_ed25519","del_replace","del_begin","del_report","del_document","del_open"):
            assert (entry in symbols)==(mode=="hybrid"),(mode,entry)
