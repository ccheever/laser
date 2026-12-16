"""Run unmodified whole packages with the actual K libraries linked in scratch."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import shutil
import subprocess
import sys
import tempfile

from adapter.install import install
sys.path.append("../checks/oracle")
from counts import totals
from typescript import configure

STYLE = Path("vendor/style")
PACKAGES = ("exact-session", "exact-session-host-engine")


def style_build(run, dest):
    code = []
    for name in (STYLE/"order").read_text().split():
        path = STYLE/name
        assert path.read_bytes() == (Path("../../engine/style")/name).read_bytes(), name
        if name.startswith("vendor/base/"):
            snap = sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))[-1]
            assert path.read_bytes() == (snap/path.name).read_bytes(), name
        for line in path.read_text().splitlines():
            # Session also links these base providers. Keep their symbols
            # private in the style assembly, except for the narrow module
            # that supplies the adapter's base_extent call.
            if name.startswith("vendor/base/") and name!="vendor/base/narrow.lsrk":
                if line=="@export_abi":
                    continue
                line=line.removeprefix("pub ")
            if not line.startswith("from "):
                code.append(re.sub(r"^(  )+", lambda m: "\t"*(len(m[0])//2), line))
    source = dest/"style.lsrk"
    source.write_text("\n".join(code)+"\n")
    v=json.loads(run(os.environ["LASER"],"verify",source,"--lean","--target=native64","--json"))
    assert v["ok"] and v["lean_certify_ok"]
    approved=v["lean_approved_sites"]
    run(os.environ["LASER"],"build",source,"--lean","--release","--emit-abi",dest,
        "--static-lib",dest/"libkstyle.a")
    return dict(sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                approved=approved,residual=v["lean_total_sites"]-approved)


def link(tree, dest):
    # Reuse the lead's content-addressed Cargo wiring, installing only
    # this group's overlays. No other session implementation changes.
    for name in ("session.rs","libsession.a"):
        shutil.copyfile(dest/name.replace("session","sources"),dest/name)
    helper = runpy.run_path("../checks/oracle/adapter/install.py")["install"]
    helper.__globals__["overlays"] = lambda tree: {}
    helper(tree,dest)
    install(tree)
    for path in (STYLE/"oracle/adapter").glob("*.rs"):
        assert path.read_bytes()==(Path("../../engine/style/oracle/adapter")/path.name).read_bytes()
        target = "build.rs" if path.name=="link.rs" else "src/"+path.name
        shutil.copyfile(path,tree/"engine/style"/target)
    style_link(tree,dest)


def style_link(tree,dest):
    # A reusable Cargo target can cache build-script output from another
    # temporary K_ABI directory. Give each archive an unambiguous link name.
    archive=dest/"libkstyle.a"
    name="style_"+hashlib.sha256(archive.read_bytes()).hexdigest()[:32]
    shutil.copyfile(archive,tree/"engine/style"/("libk"+name+".a"))
    script=(STYLE/"oracle/adapter/link.rs").read_text()
    script=script.replace('var("K_ABI")','var("CARGO_MANIFEST_DIR")')
    script=re.sub(r'let name = .*?;',f'let name = "{name}";',script)
    (tree/"engine/style/build.rs").write_text(script)
    # Retain the successful K entry names for each unmodified style test.
    binding=dest/"style.rs"
    def witness(m):
        return m[0]+"""
    if let Some(dir)=std::env::var_os("SES_STYLE_CALLS") {
        let thread=std::thread::current();
        let name=thread.name().unwrap_or("unknown");
        if !name.contains('/') {
            let _=std::fs::write(std::path::PathBuf::from(dir).join(format!("{name}@FUNCTION")), []);
        }
    }""".replace("FUNCTION",m[1])
    body,n=re.subn(r'^pub fn (es_\w+)\([^\n]*\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;',witness,binding.read_text(),flags=re.M)
    assert n
    binding.write_text(body)


def integration(run, target, dest, report):
    env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG="0",CARGO_PROFILE_TEST_DEBUG="0",
             EXACT_SESSION_TEST_PREBUILT="1",K_ABI=str(dest),CARGO_TARGET_DIR=str(target))
    env.pop("RUST_TEST_THREADS",None)
    configure(env,dest)
    report["style_native64"]=style_build(run,dest)
    # Limit the prefix of Unix socket names. The Rust tree and all
    # generated sources, binaries and temporaries remain in scratch.
    with tempfile.TemporaryDirectory(dir=target.parent,prefix="s") as tmp:
        env["TMPDIR"]=tmp
        tree=target/"ses_sources_integration"
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(env["RUST_TREE"],tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        report["browser"]=runpy.run_path("../checks/oracle/adapter/browser.py")["browser"](tree)
        calls=dest/"calls"
        calls.mkdir()
        def cargo(*args):
            cmd=["cargo",args[0],"--locked","--offline",*args[1:]]
            result["commands"].append(shlex.join(cmd))
            p=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
            label="fixtures" if "--test" in args else args[args.index("-p")+1]
            (target/("sources-"+side+"-"+label+".log")).write_text(p.stdout+p.stderr)
            if p.returncode and (args[0]=="build" or "test result:" not in p.stdout or "could not compile" in p.stderr):
                raise RuntimeError(p.stderr[-4000:])
            return p
        for side in ["stock","linked"]:
            result=report[side]={"commands":[]}
            if side=="linked":
                link(tree,dest)
            cargo("build","-p","exact-cli","--bins")
            print(side,"CLI ready",flush=True)
            for package in PACKAGES:
                p=cargo("test","--no-fail-fast","-p",package,"--","--test-threads=1")
                stats=totals(p.stdout)
                stats["exit"]=p.returncode
                assert stats["passed"]>0 and bool(stats["failed"])==bool(p.returncode)
                if p.returncode:
                    output="\n".join(re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S))
                    stats["output"]=output.replace(str(tree),"$TREE").replace(tmp,"$TMP").replace(str(target),"$TARGET")
                result[package]=stats
                print(side,package,{k:v for k,v in stats.items() if k!="output"},flush=True)
            if side=="linked":
                env["SES_STYLE_CALLS"]=str(calls)
                p=cargo("test","-p","exact-session","--test","pinned_sources","--test","style_origins","--","--test-threads=1")
                result["fixtures"]=totals(p.stdout)
                assert p.returncode==0 and result["fixtures"]["passed"]==6,p.stdout
                seen={}
                for path in sorted(calls.iterdir()):
                    case,entry=path.name.split("@",1)
                    seen.setdefault(case,[]).append(entry)
                result["style_calls"]=seen
                assert len(seen)==5,seen
                print("Linked fixtures",result["fixtures"],"style cases with K calls",len(seen),flush=True)
        for package in PACKAGES:
            a,b=(report[side][package] for side in ("stock","linked"))
            b["only_with_k"]=sorted(set(b["cases_failed"])-set(a["cases_failed"]))
            b["only_in_stock"]=sorted(set(a["cases_failed"])-set(b["cases_failed"]))
        report["matched"]=all(all(report["stock"][p][key]==report["linked"][p][key]
                                  for key in ("passed","failed","ignored","cases_failed","exit")) for p in PACKAGES)
        report["passed"]=report["matched"] and all(report["linked"][p]["exit"]==0 for p in PACKAGES)
