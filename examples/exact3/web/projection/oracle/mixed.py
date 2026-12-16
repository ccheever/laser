"""Exercise the writers and viewport roots under the original test binaries."""
import collections
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import tempfile

def summarize(stage):
    failed=[]
    for label in ("root","dependent","hatch","browser_files","viewport"):
        result=stage[label]
        if "output" in result:
            result["output"]=result["output"].replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
        if result["exit"] or not result["passed"]:
            failed.append(label)
    if failed:
        raise RuntimeError("Failed mixed test batches: "+", ".join(failed))

def mixed(run, work, report):
    rust = Path(os.environ["RUST_TREE"])
    stage = report["mixed"] = dict(commands=[], replaced=["escape","record_region_link"])
    trace = work/"calls.tsv"
    os.environ["PROJECTION_TRACE"] = str(trace)
    os.environ["PROJECTION_LIB"] = str(work)
    os.environ["RUST_TEST_THREADS"] = "1"
    os.environ["BUN_INSTALL_AUTO"] = "disable"
    lib = work/"libweb_projection_adapter.rlib"
    run("rustc","--edition=2021","--crate-name","web_projection_adapter","--crate-type=rlib",
        "-O","-L","native="+str(work),"-lstatic=projection","oracle/adapter/observed.rs","-o",lib)
    with tempfile.TemporaryDirectory(dir=work) as scratch:
        tree = Path(scratch)/"exact"
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        (tree/"target").mkdir()
        web = tree/"web"
        build = web/"build.rs"
        build.write_text(build.read_text().replace("fn main() {",'''fn main() {
    println!("cargo:rustc-link-search={}", env!("PROJECTION_LIB"));
    println!("cargo:rerun-if-changed={}/libweb_projection_adapter.rlib", env!("PROJECTION_LIB"));'''))
        path = web/"src/projection.rs"
        src = path.read_text()
        for name in stage["replaced"]:
            src, count = re.subn(r"(?ms)^pub\(crate\) fn "+name+r"\(.*?^\}",
                "pub(crate) use self::web_projection_adapter::"+name+";",src)
            assert count==1
        start=src.index("    use std::collections::BTreeSet;",src.index("fn painted_viewport_reads("))
        end=src.index("    Ok(exact_plan_analysis::viewport_reads::Reads::of_codes(",start)
        src=src[:start]+"    let (codes, handlers) = "+Path("oracle/adapter/painted.rs").read_text().rstrip()+";\n"+src[end:]
        start=src.index("fn viewport_inputs(")
        end=src.index("fn mounted_live_style_choice(",start)
        src=src[:start]+src[end:]
        stage["replaced"].extend(["painted_viewport_reads (through Reads inputs)","viewport_inputs"])
        shutil.copy("../shared/adapter/plan_view.rs",web/"src/projection_plan_view.rs")
        src+='\n#[path = "projection_plan_view.rs"]\nmod projection_plan_view;\n'
        path.write_text(src+"\nextern crate web_projection_adapter;\n")
        # Keep all tests verbatim. The browser's socket and browser-driver cases need a separate environment.
        base = ["cargo","test","--offline","--locked","--no-fail-fast","-p"]
        webpkg = base+["exact-static-web"]
        # Both controls can publish without a surviving viewport resource.
        # Require the gated and select plans to reach the actual traversal.
        painted_cases=["viewport_gate_without_facts_keeps_the_guard_bytes",
                       "viewport_select_classes_can_omit_each_others_styles"]
        cases = [
            ("root",webpkg+["--test","root","--test","root-full","--test","root-multi","--test","scope_publications"]),
            ("viewport",webpkg+["--test","viewport","--","--exact",
                "viewport_pointer_css_ignores_unread_topology","viewport_without_reads_has_no_helper_or_listener",
                *painted_cases]),
            ("dependent",base+["exact-web-routes-check"]),
            ("hatch",webpkg+["--lib","admission::hatch_plan_tests::"]),
            ("browser_files",webpkg+["--test","browser_fixture","--","--exact",
                "byte_ratchets_bound_the_delivered_closure","seeded_script_free_document",
                "seeded_delivered_bytes","seeded_exact_render_admission","counter_engine_steps","counter_closure_ratchet"]),
        ]
        for label, cmd in cases:
            trace.write_text("")
            log=work/(label+".log")
            stage["commands"].append(shlex.join(cmd))
            print(shlex.join(cmd),flush=True)
            with log.open("w") as f:
                rc=subprocess.run(cmd,cwd=tree,stdout=f,stderr=subprocess.STDOUT).returncode
            text=log.read_text()
            tests=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",text)
            hits=collections.defaultdict(list)
            for row in trace.read_text().splitlines():
                test,writer=row.split("\t")
                hits[writer].append(test)
            result=stage[label]=dict(exit=rc,tests_calling=hits)
            for i,key in enumerate(("passed","failed","ignored")):
                result[key]=sum(int(t[i]) for t in tests)
            print(label,rc,result["passed"],result["failed"],result["ignored"],flush=True)
            if rc or not result["passed"]:
                result["output"]=text[-2400:].replace(str(tree),"$COPY").replace(str(work),"$TMPDIR").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
                if not tests: raise RuntimeError(result["output"])
        for label in ("root","dependent"):
            assert stage[label]["tests_calling"].get("escape")
        assert any(stage[b]["tests_calling"].get("record_region_link") for b,_ in cases)
        hits=stage["viewport"]["tests_calling"].get("painted",[])
        assert set(painted_cases)<=set(hits), (painted_cases,hits)
        assert stage["viewport"]["passed"]==4
        summarize(stage)
