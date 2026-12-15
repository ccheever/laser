"""Run a second native adapter with selectable early returns in the generated bindings."""
import os, re, subprocess
from run_tree import here,out,rust,run,flags,evidence

def check_calls(src):
    # No instrumentation in the stock suites. This independent link uses the
    # very same overlaid Rust sources and the same release archive.
    probe=out/"negative"
    probe.mkdir(exist_ok=True)
    env=flags()
    case=here/"oracle/adapter/calls.rs"
    run("rustc",*env,case,"-o",probe/"reference",cwd=rust)
    expected=run("./reference",cwd=probe)
    def hook(m):
        return m[0]+f'''
    if let Ok(skip)=std::env::var("LA_TREE_SKIP") {{
        if skip=="all" || skip=="{m[1]}" {{ return Ok(Default::default()) }}
    }}
'''
    ffi=(out/"tree.rs").read_text()
    patched,n=re.subn(r"pub fn (la_\w+)\([^\n]*?\) -> Result<[^\n]+?\{",hook,ffi)
    assert n>0
    (probe/"hook.rs").write_text(patched)
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=tree_k",
        "-Copt-level=2",probe/"hook.rs",f"-Lnative={out}","-lstatic=tree","-o",probe/"libtree_k.rlib",cwd=rust)
    libs=flags.dependencies
    deps=[arg for arg in env if arg.startswith("-Ldependency=")]
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name=exact_layout",
        "-Copt-level=2",src/"lib.rs",*deps,"--extern",f"tree_k={probe}/libtree_k.rlib",
        "--extern",f"exact_layout_unit={libs['exact_layout_unit']}","--extern",f"hashbrown={libs['hashbrown']}",
        "-o",probe/"libexact_layout.rlib",cwd=rust)
    run("rustc","--edition=2024","-Copt-level=2","-Cpanic=abort",case,*deps,f"-Ldependency={probe}",
        "--extern",f"exact_layout={probe}/libexact_layout.rlib","-o",probe/"calls",cwd=rust)
    assert run("./calls",cwd=probe)==expected
    refused=[]
    for name in ["all","la_rendered_text","la_text_scan_step","la_tree_project_admission",
                 "la_tree_mutations_begin_turn","la_tree_project_index","la_box_children_step",
                 "la_tree_state_step","la_tree_state_value","la_tree_project_node","la_tree_project_length",
                 "la_tree_text_request","la_tree_project_deps","la_tree_project_limit","la_tree_project_flex","la_tree_undo_place","la_tree_restore_request"]:
        p=subprocess.run(["./calls"],cwd=probe,env={**os.environ,"LA_TREE_SKIP":name},
                         capture_output=True,text=True,timeout=30)
        assert p.returncode!=0 or p.stdout!=expected,("adapter accepted skipped call",name)
        refused.append(name)
    evidence["skipped_calls_refused"]=refused
    print("Adapter bypasses refused",len(refused),flush=True)
