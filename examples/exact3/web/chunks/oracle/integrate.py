from pathlib import Path
import os
import re
import subprocess as sp
import shutil

adapter=Path("oracle/adapter").resolve()

def types(src):
    policy=(src/"chunk_policy.rs").read_text()
    return policy[policy.index("pub(crate) type ImportMap"):policy.index("/// Each scripted")] + policy[policy.index("#[derive"):policy.index("fn is_strict_sha256")]

buffer=(adapter/"buffer.rs").read_text()

def closure():
    return (adapter/"oxc.rs").read_text()+(adapter/"closure.rs").read_text()

def install(src,dest):
    (dest/"chunk_closure.rs").write_text(buffer+closure())
    api=(src/"chunk_api.rs").read_text()
    body=api[:api.index("    let mut nested_total")] + (adapter/"ratchets.rs").read_text()
    (dest/"chunk_api.rs").write_text(body)
    (dest/"chunk_policy.rs").write_text(types(src)+buffer+(adapter/"policy.rs").read_text())

def link(d):
    sp.run(["rustc","--edition=2021","--crate-type=rlib","--crate-name=chunks","-O",d/"abi/chunks.rs",
           "-L",d,"-lstatic=chunks","-o",d/"libchunks.rlib"],check=True)

    # The unmodified binding above goes into the integrated Cargo suites.
    src=(d/"abi/chunks.rs").read_text()
    pattern=r"(laser_(web_\w+)\([^\n]+\n    LaserError::from_status\(st\)\?;\n    )Ok\(out_ret\)"
    traced,n=re.subn(pattern,lambda m: m[1]+f'Ok(crate::returned("{m[2]}", out_ret))',src)
    assert n and n==len(re.findall(r"^pub fn web_",src,re.M))
    (d/"checked.rs").write_text(traced+Path("oracle/trace.rs").read_text())
    sp.run(["rustc","--edition=2021","--crate-type=rlib","--crate-name=chunks","-O",d/"checked.rs",
           "-L",d,"-lstatic=chunks","-o",d/"libchecked.rlib"],check=True)

def suite(d,tree,opts,log):
    cmd=["cargo","test","--offline","--locked","--no-fail-fast",*opts]
    env=dict(os.environ, RUSTC_WRAPPER=str(adapter/"wrapper.py"),WEB_CHUNKS_LIB=str(d),RUST_TEST_THREADS="2", RUSTDOCFLAGS=f"-L dependency={d} --extern chunks={d}/libchunks.rlib")
    with log.open("w") as stream:
        r=sp.run(cmd,cwd=tree,env=env,stdout=stream,stderr=sp.STDOUT)
    result=log.read_text()
    # Browser tests also print the summaries of filtered subprocesses.
    counts=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; 0 measured; 0 filtered out;",result,re.M)
    return dict(command=" ".join(cmd),code=r.returncode,suites=len(counts),
                **{k:sum(int(x[i]) for x in counts) for i,k in enumerate(("passed","failed","ignored"))})

def force_pages(code):
    # Exercise exactly the integrated code with every field fragmented.
    assert "const PACKED: usize = PAGE_BYTES;" in code
    return (code.replace("const PACKED: usize = PAGE_BYTES;", "const PACKED: usize = 0;")
                .replace("const WINDOW: usize = 65536;", "const WINDOW: usize = 64;")
                .replace("chunks::took(", "chunks::page_took("))

def generate(d,tree,libs,name="generate",pages=False):
    import json
    from link import compile_rs
    src=tree/"web/src"
    text=f'#[path="{src}/chunk_policy.rs"] mod policy;\n'
    text+='mod adapted {use super::policy::{DocumentCspPolicy,ChunkCapabilities,CspError,ImportMap};\n'
    text+=buffer+(adapter/"policy.rs").read_text()+"}\n"+Path(f"oracle/{name}.rs").read_text()
    if pages: text=force_pages(text)
    binary=compile_rs(d,tree,libs,name,text,["--extern",f"chunks={d}/libchecked.rlib"])
    return json.loads(sp.check_output([binary]))

def integrated(d,tree,work):
    # The disposable copy keeps every test, fixture, dependency and manifest.
    target=d/"exact3"
    shutil.copytree(tree,target,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    install(tree/"web/src", target/"web/src")
    results={}
    for package in ["exact-web-bake","exact-web-routes-check","exact-static-web"]:
        log=work/(package+".log")
        results[package]=suite(d,target,["-p",package],log)
        print(results[package],flush=True)
        if package=="exact-static-web":
            results[package]["chunk_tests"]=len(re.findall(r"^test chunk_api::tests::.* \.\.\. ok$",log.read_text(),re.M))
        results[package]["refusals"]=excerpts(log)
        if results[package]["code"]:
            print(log.read_text()[-1600:])
    return results

def generate_js(d,tree,libs):
    import link as rust
    text=rust.header(tree)+f'#[path="{tree}/web/src/chunk_closure.rs"] mod closure;\n'
    text+="mod adapted {"+buffer+closure()+"}\n"
    text+=Path("oracle/generate_js.rs").read_text()
    binary=rust.compile_rs(d,tree,libs,"generate_js",text,["--extern",f"chunks={d}/libchecked.rlib"])
    return int(sp.check_output([binary]))

def adapter_probe(d,tree,libs,pages=False):
    import link as rust
    api=(tree/"web/src/chunk_api.rs").read_text()
    original=api[api.index("pub fn check_chunk_ratchets"):api.index("    let mut nested_total")]
    original+=(adapter/"ratchets.rs").read_text()+buffer+(adapter/"policy.rs").read_text()
    original+=closure().replace("use std::collections::{BTreeMap, BTreeSet};","use std::collections::BTreeSet;")
    skipped=forwarded=discarded=original
    for name,value,args in [
        ("session_names",'Err(String::new())',"session"),
        ("close_templates",'Err(String::new())',"templates,session"),
        ("missing_session_helpers",'Err(String::new())',"module_source,required"),
        ("check_chunk_ratchets","Ok(0)","chunk_utf8_bytes,spans"),
        ("digest","String::new()","bytes"), ("inline_digest","String::new()","bytes"),
        ("policies","Ok(serde_json::Value::Null)","documents,files,map,verified,wasm"),
        ("inline_scripts","Ok(Vec::new())","html"),
        ("build_document_csp","Ok(String::new())","h,c"),
        ("build_document_csp_v2","Ok(String::new())","p"),
        ("build_document_csp_with_connect","Ok(String::new())","h,c,origins")
    ]:
        def inject(body,expr):
            pos=body.index("{",body.index("fn "+name+"("))+1
            return body[:pos]+"return "+expr+";"+body[pos:]
        skipped=inject(skipped,value)
        module="reference" if name in ("check_chunk_ratchets","session_names","close_templates","missing_session_helpers") else "policy"
        answer=f"super::{module}::{name}({args})"
        forwarded=inject(forwarded,answer)
        discarded=inject(discarded,"{ let _ = super::adapted::"+name+"("+args+"); "+answer+" }")
    text=rust.header(tree)
    for name,body in [("adapted",original),("skipped",skipped),("forwarded",forwarded),("discarded",discarded)]:
        text+=f'#[allow(unreachable_code,unused_variables)] mod {name} {{\n'
        text+='use super::policy::{DocumentCspPolicy,ChunkCapabilities,CspError,ImportMap};\n'
        text+='use super::reference::{FunctionSpan,ChunkRatchetError};\n'+body+"}\n"
    text+=Path("oracle/adapter_probe.rs").read_text()
    if pages:
        text=force_pages(text)
        # Reuse the same substitution controls without rerunning the
        # independent, single-slice ratchet corpus.
        text=text[:text.index("    let mut seed =")]+'    println!("{} {} {} {}", bypass.len(), rust.len(), corrupted.len(), discarded.len());\n}\n'
    binary=rust.compile_rs(d,tree,libs,"adapter_probe",text,["--extern",f"chunks={d}/libchecked.rlib"])
    return map(int,sp.check_output([binary]).split())

def diagnose(tree,work,web_log):
    """Repeat the failing tests alone in a second tree without any adapter."""
    log=web_log.read_text()
    tests=re.findall(r"^test (\S+) \.\.\. FAILED$",log,re.M)
    targets=re.findall(r"error: test failed, to rerun pass .-p exact-static-web (--lib|--test [^\s`]+)",log)
    if not tests or not targets: return {}
    cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-static-web"]
    for target in targets: cmd+=target.split()
    cmd+=["--","--exact",*tests]
    control=work/"original.log"
    with control.open("w") as stream:
        r=sp.run(cmd,cwd=tree,env=dict(os.environ,RUST_TEST_THREADS="2"),stdout=stream,stderr=sp.STDOUT)
    text=control.read_text()
    failed=re.findall(r"^test (\S+) \.\.\. FAILED$",text,re.M)
    return dict(code=r.returncode,selected=len(tests),failed=len(failed),
                unmatched=sorted(set(tests)-set(failed)),command=" ".join(cmd))

def excerpts(log):
    text=log.read_text()
    result=[]
    for name in re.findall(r"^test (\S+) \.\.\. FAILED$",text,re.M):
        section=text.partition("---- "+name+" stdout ----")[2].split("----",1)[0]
        message=section.partition("panicked at ")[2].splitlines()
        reason=" ".join(message[:2])[:240]
        reason=re.sub(r"/(home|Users)/[^/]+", "~",reason)
        reason=re.sub(r"/[^ ]*?/web-tree/", "<tree>/",reason)
        reason=re.sub(r"/[^ ]*?/\.tmp[^/]+/", "<tmp>/",reason)
        result.append([name,reason])
    return result
