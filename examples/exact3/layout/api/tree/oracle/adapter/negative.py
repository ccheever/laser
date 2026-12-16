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
        # A skipped search returns its exhausted sentinel. A skipped
        # refusal cursor yields, so no loop can follow a spurious child.
        neutral={"la_tree_project_next":"u32::MAX","la_tree_project_search":"u32::MAX",
                 "la_tree_refusal_request":"3"}.get(m[1],"Default::default()")
        return m[0]+f'''
    if let Some((method,expected))=crate::WITNESS.get() {{
        if expected=="{m[1]}" {{
            if std::env::var("LA_TREE_OMIT").as_deref()==Ok(method) {{
                eprintln!("omitted {{}}",method);
                return Ok({neutral})
            }}
            crate::WITNESS.set(None);
        }}
    }}
    if let Ok(skip)=std::env::var("LA_TREE_SKIP") {{
        if skip=="all" || skip=="{m[1]}" {{
            eprintln!("early return: {{}}",skip);
            return Ok({neutral})
        }}
    }}
'''
    ffi=(out/"tree.rs").read_text()
    patched,n=re.subn(r"pub fn (la_\w+)\([^\n]*?\) -> Result<[^\n]+?\{",hook,ffi)
    assert n>0
    # Keep successful calls intact and corrupt one returned journal field.
    # This catches a host that ignores the answer and replays its own copy.
    replacements={
        "la_tree_calculation":"result[0]^=16",
        "la_tree_calc_read":"dst[0]=0x4045000000000000",
        "la_tree_calc_resolve":"dst[0]^=1",
        "la_tree_calc_pop":"header[0]^=1",
        "la_tree_page_insert":"result[0]^=16",
        "la_tree_page_write":"dst[0]=65",
        "la_tree_style_field":"if cursor[1]!=0 {dst[0]=88}",
        "la_tree_ancestor_page":"data[31]=0",
        "la_tree_node_push":"wire[10]^=8",
        "la_tree_node_push.ordinal":"meta[2]^=1",
        "la_tree_node_take":"if !retire {wire[11]^=1}",
        "la_tree_restore_ticket":"m[24+56*index as usize+11]^=1",
        "la_tree_remove_save":"h[5]^=8",
        "la_tree_remove_save.ordinal":"if parent!=0 {h[4]^=1}",
        "la_tree_remove_child":"if restore {child[2]^=8}",
        "la_tree_remove_finish":"if restore {m[36]^=1}",
    }
    for symbol,change in replacements.items():
        end=patched.index("    Ok(out_ret)",patched.index("pub fn "+symbol.split(".")[0]+"("))
        patched=patched[:end]+f'''    if out_ret && std::env::var("LA_TREE_REPLACE").as_deref()==Ok("{symbol}") {{
        eprintln!("replaced {symbol}");
        {change};
    }}
'''+patched[end:]
    patched+="\nstd::thread_local! {pub static WITNESS:std::cell::Cell<Option<(&'static str,&'static str)>>=std::cell::Cell::new(None); }\n"
    (probe/"hook.rs").write_text(patched)
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=tree_k",
        "-Copt-level=2",probe/"hook.rs",f"-Lnative={out}","-lstatic=tree","-o",probe/"libtree_k.rlib",cwd=rust)
    libs=flags.dependencies
    deps=[arg for arg in env if arg.startswith("-Ldependency=")]
    # Only the instrumented build can seed the otherwise private epoch.
    style=src/"style.rs"
    original=style.read_text()
    style.write_text(original+"\nimpl SimpleTree {pub fn seed_turn_for_probe(&mut self, n:u64){self.turn=Epoch(n)}}\n")
    try:
        run("rustc","--edition=2021","--crate-type=rlib","--crate-name=exact_layout",
            "-Copt-level=2",src/"lib.rs",*deps,"--extern",f"tree_k={probe}/libtree_k.rlib",
            "--extern",f"exact_layout_unit={libs['exact_layout_unit']}","--extern",f"hashbrown={libs['hashbrown']}",
            "-o",probe/"libexact_layout.rlib",cwd=rust)
    finally:
        style.write_text(original)
    turn=here/"oracle/adapter/turn.rs"
    stock=(rust/"layout/api/src/style.rs").read_text()
    a=stock.index("    pub fn begin_turn(&mut self)")
    b=stock.index("\n    }",a)+6
    (probe/"counter.rs").write_text("impl Counter {"+stock[a:b]+"}")
    (probe/"turn.rs").write_text(turn.read_text())
    run("rustc",*env,"--cfg","stock",probe/"turn.rs","-o",probe/"stock_turn",cwd=rust)
    run("rustc","--edition=2024","-Copt-level=2","-Cpanic=abort",probe/"turn.rs",*deps,f"-Ldependency={probe}",
        "--extern",f"exact_layout={probe}/libexact_layout.rlib","-o",probe/"adapted_turn",cwd=rust)
    turns={}
    for start in range(2**64-3,2**64):
        results=[]
        for name in ("stock_turn","adapted_turn"):
            reply=subprocess.run(["./"+name,str(start)],cwd=probe,capture_output=True,text=True,timeout=30)
            evidence["commands"].append(f"./{name} {start}")
            assert reply.returncode in (0,77) and reply.stdout.strip(),(start,reply)
            results.append((reply.returncode,reply.stdout.strip()))
        assert results[0]==results[1],(start,results)
        turns[str(start)]=results[0]
    evidence["turn_boundaries"]=turns
    print("Integrated turn boundaries",turns,flush=True)
    run("rustc","--edition=2024","-Copt-level=2","-Cpanic=abort",case,*deps,f"-Ldependency={probe}",
        "--extern",f"exact_layout={probe}/libexact_layout.rlib","-o",probe/"calls",cwd=rust)
    driver=here/"oracle/adapter/methods.rs"
    run("rustc","--edition=2024","-Copt-level=2","-Cpanic=abort",driver,*deps,f"-Ldependency={probe}",
        "--extern",f"tree_k={probe}/libtree_k.rlib","--extern",f"exact_layout={probe}/libexact_layout.rlib","-o",probe/"methods",cwd=rust)
    methods=run("./methods",cwd=probe).splitlines()
    required=set()
    for path,marker in [("style/tree.rs","impl LayoutTree for SimpleTree"),("job_tree.rs","impl TreeMutations for SimpleTree")]:
        original=(rust/"layout/api/src"/path).read_text().split(marker,1)[1]
        required.update(re.findall(r"^    fn (\w+)\(",original,re.M))
    assert required<=set(methods),sorted(required-set(methods))
    for method in methods:
        result=subprocess.run(["./methods"],cwd=probe,env={**os.environ,"LA_TREE_OMIT":method},
                              capture_output=True,text=True,timeout=30)
        evidence["commands"].append("LA_TREE_OMIT="+method+" ./methods")
        assert result.returncode!=0 and "omitted "+method in result.stderr,method
    evidence["skipped_methods_refused"]=methods
    print("Method bypasses refused",len(methods),flush=True)
    chain=here/"oracle/adapter/chain.rs"
    run("rustc",*env,chain,"-o",probe/"stock_chain",cwd=rust)
    run("rustc","--edition=2024","-Copt-level=2","-Cpanic=abort",chain,*deps,f"-Ldependency={probe}",
        "--extern",f"exact_layout={probe}/libexact_layout.rlib","-o",probe/"adapted_chain",cwd=rust)
    reference=run("./stock_chain",cwd=probe)
    actual=run("./adapted_chain",cwd=probe)
    assert reference==actual,(reference,actual)
    evidence["rollback_polls"]=[int(line.split()[1]) for line in reference.splitlines()]
    actual=run("./calls",cwd=probe)
    def contents(trace):
        return [s for s in trace.splitlines() if s.startswith("contents ")]
    assert contents(expected) and contents(actual)==contents(expected),(contents(actual),contents(expected))
    evidence["contents"]=contents(actual)
    assert actual==expected
    journal=[s for s in actual.splitlines() if s.startswith("journal ")]
    assert len(journal)==12
    evidence["journal"]=journal
    refused=[]
    for symbol in replacements:
        reply=subprocess.run(["./calls"],cwd=probe,env={**os.environ,"LA_TREE_REPLACE":symbol},
                             capture_output=True,text=True,timeout=30)
        evidence["commands"].append("LA_TREE_REPLACE="+symbol+" ./calls")
        assert "replaced "+symbol in reply.stderr,symbol
        assert reply.returncode!=0 or reply.stdout!=expected,("accepted corrupt K answer",symbol)
        refused.append(symbol)
    evidence["replaced_answers_refused"]=refused
    print("Journal replacements refused",len(refused),flush=True)
    panics={}
    for case_name in ["stale-read","stale-write","anonymous-write","cycle","index","cycle-index","stale-index","local-cycle","local-index","index-wide"]:
        answers=[]
        for program in ["reference","calls"]:
            result=subprocess.run(["./"+program,case_name],cwd=probe,capture_output=True,text=True,timeout=30)
            evidence["commands"].append(f"./{program} {case_name}")
            assert result.returncode==77 and result.stdout.strip(),(case_name,program,result)
            answers.append(result.stdout.strip())
        assert answers[0]==answers[1],(case_name,answers)
        panics[case_name]=answers[0]
    evidence["panic_payloads"]=panics
    paths=[src/"style.rs",src/"job_tree.rs",*(src/"style").glob("*.rs")]
    entries={symbol for path in paths for symbol in re.findall(r"(?:tree_k|k)::(la_\w+)\(",path.read_text())}
    assert entries and entries.issubset(set(re.findall(r"pub fn (la_\w+)",ffi)))
    bits="la_tree_project_bits"
    assert bits in entries
    # The bitmap plan entry is reached only by in-module Rust tests.
    admission=(src/"style/admission.rs").read_text()
    start=admission.index("#[derive(Default)]\npub(super) struct RefusingChildren")
    end=admission.index("fn classify_part(",start)
    test_at=admission.rindex("#[test]")
    # This unit only needs std and the generated bindings. The release
    # Cargo dependencies use panic=abort and cannot link a libtest binary.
    module=(here/"oracle/adapter/writes.rs").read_text().split("fn tree_count",1)[-1]
    module="fn tree_count"+module+"mod admission {\nuse super::tree_count;\n"+admission[start:end]+admission[test_at:]
    (probe/"unit.rs").write_text(module)
    run("rustc","--edition=2021","--test",probe/"unit.rs",
        "--extern",f"tree_k={probe}/libtree_k.rlib","-o",probe/"unit",cwd=rust)
    test=["./unit","rotations_and_splices_match_the_child_order_across_words","--nocapture"]
    assert "1 passed" in run(*test,cwd=probe)
    refused=[]
    for name in ["all",*sorted(entries)]:
        cmd=test if name==bits else ["./calls"]
        p=subprocess.run(cmd,cwd=probe,env={**os.environ,"LA_TREE_SKIP":name},
                         capture_output=True,text=True,timeout=30)
        evidence["commands"].append("LA_TREE_SKIP="+name+" "+" ".join(cmd))
        assert "early return: "+name in p.stderr,("adapter never entered",name)
        assert p.returncode!=0 or (name!=bits and p.stdout!=expected),("adapter accepted skipped call",name)
        refused.append(name)
    evidence["skipped_calls_refused"]=refused
    print("Adapter bypasses refused",len(refused),flush=True)
