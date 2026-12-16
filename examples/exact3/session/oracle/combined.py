"""One private scratch graph. A repeated provider must have identical bytes."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import shutil
import subprocess
import tempfile
from records import exercise


IMPORT=re.compile(r'^from "([^"]+)" import (.+)$',re.M)


def dependency(path,dest,seen):
    """Stage nested vendor imports once. Only rewrite the import paths in scratch."""
    path=path.resolve()
    if path in seen:
        return
    seen.add(path)
    name=path.name
    target=dest/name
    def resolve(match):
        child=path.parent/match[1]
        if child.is_file():
            dependency(child,dest,seen)
        return f'from "{child.name}" import {match[2]}'
    content=IMPORT.sub(resolve,path.read_text()).encode()
    if target.exists() and target.read_bytes()!=content:
        raise ValueError(f"{path} conflicts with another provider named {name}")
    target.write_bytes(content)


def waits_module(group,dest,groups):
    """Keep the wait compiler's private closure with one copy of base."""
    chunks=[]
    for rel in (group/"sources.order").read_text().split():
        path=group/rel
        source=path.read_text()
        if rel.startswith("vendor/base/"):
            dependency(path,dest,set())
            continue
        if "checks" in groups and rel.startswith("vendor/syntax/") and path.name!="lex_raw.lsrk":
            other=Path("checks/vendor/contract/syntax")
            if path.name!="shared.lsrk": other=other/"lex"
            if path.read_bytes()!=(other/path.name).read_bytes():
                raise ValueError(f"{path} differs from checks syntax provider")
            continue
        if rel.startswith("vendor/"):
            source=source.replace("@export_abi\n","")
            source=source.replace("pub fn plan_code_iter(","@export_abi\npub fn plan_code_iter(")
            source=re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),source,flags=re.M)
        chunks.append(IMPORT.sub("",source))
    shared='from "types.lsrk" import SesSpan, SesRevisions, SesRequest, SesCompletion, SesObservation'
    return "\n".join([shared,*chunks])


def namespaced(group,source):
    # Both the host writer and the launch driver have a completion
    # handler. Qualify the launch export and its callers in scratch.
    if group=="cli":
        # The staffed group owns the public ses_cli_* namespace. The
        # lead replay exercises its prior, differently shaped functions
        # against the same providers without aliasing either ABI.
        return source.replace("ses_cli_","ses_lead_cli_")
    if group=="hosting":
        source=re.sub(r"\bses_host_complete\b","ses_host_launch_complete",source)
        source=re.sub(r"\btest_ses_host_stale\b","test_ses_host_launch_stale",source)
        if "ses_host_alias_insert" not in source and "SesHostLink" not in source:
            source=re.sub(r"\bses_host_link\b","ses_hosting_link",source)
        source=re.sub(r"\bSesHostOffer\b","SesHostingOffer",source)
    if group=="inspect":
        source=re.sub(r"\bHOST_HEX\b","INSPECT_HOST_HEX",source)
        # Inspection uses the schema shipped with the engine property
        # reader. Editing uses kernel/schema. Keep each ROM and all its
        # internal users together, leaving strings and comments intact.
        pattern=r'(?m)b?"(?:\\.|[^"\\])*"|//[^\n]*|\b(?:sc_|SC_)\w+'
        source=re.sub(pattern,lambda m: "inspect_"+m[0] if m[0].startswith(("sc_","SC_")) else m[0],source)
        return source
    if group=="origin":
        source=re.sub(r"\bSesTransportRoot\b","SesOriginRoot",source)
        if "ses_under_root(edit scan:" in source:
            source=source.replace("ses_under_root(edit scan:","ses_origin_scan(edit scan:")
            source=source.replace('from "transport.lsrk" import ses_under_root, SesOriginRoot, SesTransportCursor','')
            source+="\n"+Path("oracle/origin_scan.lsrk").read_text()
    if group=="hosting" and "ses_host_argument(rows:,count: rows.len,index:)" in source:
        source=source.replace("ses_host_argument(rows:,count: rows.len,index:)","ses_checkpoint_splice(rows:,count: rows.len,index:)")
        source+="\n"+Path("oracle/checkpoint_splice.lsrk").read_text()
    return source


def sync_check_provider(copy):
    # The checks writer retains its own snapshot. Use the same newer
    # syntax reader in both the lead's joined library and isolated run.
    source=Path("vendor/contract/syntax/members/test_steps.lsrk")
    if (copy/source).is_file():
        assert source.read_bytes()==(Path("..")/source.relative_to("vendor")).read_bytes()
        shutil.copyfile(source,copy/source)


def sync_jobs_provider(copy):
    # The upstream metadata bounds fixes are beyond the end of the
    # name reader. Require its compiled prefix to remain identical.
    path=Path("vendor/forma/edit/wide.lsrk")
    source=Path("../forma/edit/wide.lsrk")
    if (copy/path).is_file():
        marker="fn forma_edit_agree("
        assert source.read_text().index(marker)>0
        assert source.read_text().split(marker)[0]==(copy/path).read_text().split(marker)[0]
        shutil.copyfile(source,copy/path)


def module(group, dest, groups):
    name=group.name
    if name=="waits":
        return waits_module(group,dest,groups)
    if name=="checks" and (group/"oracle/stage.py").exists():
        root=dest/"snapshot"
        group=Path(shutil.copytree(group,root/"session/checks",symlinks=True))
        shutil.copyfile("types.lsrk",root/"session/types.lsrk")
        shutil.copytree("shared",root/"session/shared")
        for peer in ("contract","base"):
            (root/peer).symlink_to(Path("..",peer).resolve())
        sync_check_provider(group)
    if name=="jobs" and (group/"vendor/forma/edit/wide.lsrk").exists():
        root=dest/"snapshot"
        group=Path(shutil.copytree(group,root/"session/jobs",symlinks=True))
        shutil.copyfile("types.lsrk",root/"session/types.lsrk")
        shutil.copytree("shared",root/"session/shared")
        for peer in ("contract","kernel","base","forma"):
            (root/peer).symlink_to(Path("..",peer).resolve())
        sync_jobs_provider(group)
    stage=group/"oracle/stage.py"
    if name in ("checks","sources","jobs","editing","cli") and stage.exists():
        cwd=Path.cwd()
        try:
            os.chdir(group)
            source=runpy.run_path("oracle/stage.py")["stage"](dest,"joined",{})
            if name=="editing" and "inspect" in groups:
                # The inspection reader embeds the full Contract records.
                provider=dest/"cli_shared.lsrk"
                if provider.read_bytes()!=Path("../inspect/contract/shared.lsrk").read_bytes():
                    raise ValueError("editing and inspection use different Contract records")
                provider.unlink()
                source=re.sub(r'^from "cli_shared.lsrk" import .*$','',source,flags=re.M)
            if name=="checks" and "waits" in groups:
                # The raw lexer lends a private CsRawToken and constants.
                # Place the shared syntax closure in this root module.
                provider=dest/"cs.lsrk"
                body=re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),provider.read_text(),flags=re.M)
                provider.unlink()
                source=body+"\n"+re.sub(r'^from "cs.lsrk" import .*$',"",source,flags=re.M)
            return source
        finally:
            os.chdir(cwd)
    order=group/"sources.order"
    if order.exists():
        files=[group/p.strip() for p in order.read_text().splitlines() if p.strip() and not p.startswith("#")]
    else:
        files=sorted(group.glob("*.lsrk"))
    if not files:
        raise ValueError(f"{name} has no K implementation yet")
    source=[]
    seen=set()
    if name=="resident":
        dependency(Path("shared/engine_registry.lsrk"),dest,seen)
        source.append(Path("registry_join.lsrk").read_text())
    if name=="archive":
        source.append((group/"vendor/studio/board.lsrk").read_text())
    shared_board=name=="inspect" and "archive" in groups
    for f in files:
        if shared_board and f.name=="board.lsrk":
            if f.read_bytes()!=Path("archive/vendor/studio/board.lsrk").read_bytes():
                raise ValueError(f"{f} differs from archive studio provider")
            continue
        if f.relative_to(group).parts[0]=="vendor" and name!="archive":
            dependency(f,dest,seen)
    files=[f for f in files if f.relative_to(group).parts[0]!="vendor"]
    local={f.resolve() for f in files if f.name!="types.lsrk"}
    # All three consumers publish the same host writer and some
    # consume the same identity and engine readers. Emit each once.
    common={
        "hosting": {"joined/writer.lsrk": "selection/closure/writer.lsrk"},
        "inspect": {
            "host/identity.lsrk": "selection/closure/identity.lsrk",
            "host/writer.lsrk": "hosting/joined/writer.lsrk" if "hosting" in groups else "selection/closure/writer.lsrk",
            **{f"host/{key}.lsrk": f"hosting/joined/{key}.lsrk" for key in ("model","selection","lib")},
        },
    }
    for f in files:
        peer=common.get(name,{}).get(str(f.relative_to(group)))
        if peer and peer.split("/")[0] in groups:
            if peer=="hosting/joined/model.lsrk" and f.read_bytes()!=Path(peer).read_bytes():
                # The updated writer no longer needs two private records.
                # Preserve them for inspection and check the rest bytewise.
                text=f.read_text()
                start=text.index("record EaCapabilityInfo:")
                end=text.index("fn ea_delivered(",start)
                assert text[:start]+text[end:]==Path(peer).read_text()
                source.append(text[start:end])
                continue
            if f.read_bytes()!=Path(peer).read_bytes():
                raise ValueError(f"{f} differs from shared provider {peer}")
            continue
        if f.name=="types.lsrk" and f.read_bytes()==Path("types.lsrk").read_bytes():
            continue
        def relocate(match):
            path=f.parent/match[1]
            if shared_board and path.name=="board.lsrk":
                return ""
            if path.resolve() in local or path.stem in groups:
                return ""
            if path.is_file():
                dependency(path,dest,seen)
            elif (group/match[1]).is_file():
                dependency(group/match[1],dest,seen)
            return f'from "{path.name}" import {match[2]}'
        source.append(IMPORT.sub(relocate,f.read_text()))
    return "\n".join(source)


def share_reader(provider,names,body):
    published=provider.read_text()
    for symbol in names:
        pattern=rf"^(?:pub )?((?:record|fn) {re.escape(symbol)}\b.*(?:\n\t.*)*)"
        expected=re.findall(pattern,published,re.M)
        embedded=re.findall(pattern,body,re.M)
        if len(expected)!=1 or expected!=embedded:
            raise ValueError(f"{provider.name} differs from embedded {symbol}")


def assemble(groups,dest,report):
    shutil.copyfile("types.lsrk",dest/"types.lsrk")
    imports=defaultdict(list)
    bodies=[]
    exports={}
    for name in groups:
        group=Path(name)
        stage=dest/("group_"+name)
        stage.mkdir()
        src=namespaced(name,module(group,stage,groups))
        if name=="commands" and Path("cli/sources.order").exists():
            extra=dest/"lead_cli"
            extra.mkdir()
            src+="\n"+namespaced("cli",module(Path("cli"),extra,groups))
            for path in extra.glob("*.lsrk"):
                body=path.read_text()
                if path.name=="commit_text.lsrk":
                    body=namespaced("cli",body)
                target=stage/path.name
                if target.exists() and target.read_text()!=body:
                    raise ValueError(f"Different command providers for {path.name}")
                target.write_text(body)
        for f in stage.glob("*.lsrk"):
            target=dest/f.name
            if target.exists() and target.read_bytes()!=f.read_bytes():
                raise ValueError(f"{name} has conflicting dependency {target.name}")
            shutil.copyfile(f,target)
        exports[name]=re.findall(r"^pub fn (\w+)\(",src,re.M)
        body=[]
        for line in src.splitlines():
            item=IMPORT.fullmatch(line)
            if not item:
                body.append(line)
                continue
            provider,names=item.groups()
            leaf=Path(provider).name
            if leaf.removesuffix(".lsrk") in groups:
                continue
            for symbol in names.split(","):
                if symbol.strip() not in imports[leaf]:
                    imports[leaf].append(symbol.strip())
        bodies.append("// "+name+"\n"+"\n".join(body))
    # Newer snapshots carry direct imports for definitions that another
    # consumer already embeds. Compare every imported body before sharing.
    for owner,file,types in (("editing","jobs_forma.lsrk",["FormaScan"]),
                            ("inspect","ses_publication.lsrk",[]),
                            ("checks","hits.lsrk",[])):
        if owner in groups and file in imports:
            share_reader(dest/file,imports[file]+types,"\n".join(bodies))
            del imports[file]
    if "waits" in groups:
        # Plan's certify no_alloc follows base_validate only within the
        # same K module. Preserve every certification and share private
        # decoder helpers by placing each matched base file here once.
        base=[]
        for name in ("fields","cursor","text","radix","number","pull","json","ignore","digest"):
            provider=dest/(name+".lsrk")
            if provider.exists():
                imports.pop(provider.name,None)
                code=IMPORT.sub("",provider.read_text()).replace("@export_abi\n","")
                # Private in-module calls share the parser's certification.
                # Other modules may also import the same base snapshot.
                code=re.sub(r"^pub fn ","fn ",code,flags=re.M)
                base.append(re.sub(r"^(  )+",lambda m:"\t"*(len(m[0])//2),code,flags=re.M))
        bodies[:0]=base
    src="".join(f'from "{file}" import {", ".join(names)}\n' for file,names in imports.items())
    src+="\n".join(bodies)+"\n"
    report["modules"]=exports
    report["inputs"]={f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(dest.glob("*.lsrk"))
                      if f.name not in ("records.lsrk","relay.lsrk")}
    report["sha256"]=hashlib.sha256(src.encode()).hexdigest()
    (dest/"session.lsrk").write_text(src)


def link_transport_owner(dest,run,laser,report):
    """Match transport/oracle/run.py's native owner and Send projection."""
    client=Path("transport/client.lsrk").read_text()
    if "owner SesTransportLine:" not in client:
        return
    directories=Path("transport/directories.lsrk").read_text()
    delivered=directories[directories.index("fn ses_transport_delivered("):].split("\n\n",1)[0]
    owner=client[client.index("fn ses_client_attach("):client.index("@export_abi\npub fn ses_client_info")]
    text=Path("transport/vendor/base/text.lsrk").read_text().replace("@export_abi\n","").replace("pub fn ","fn ")
    source="\n".join(['from "types.lsrk" import SesRequest, SesCompletion, SesClient',text,delivered,owner])
    native=dest/"native"
    native.mkdir()
    shutil.copyfile("types.lsrk",native/"types.lsrk")
    (native/"line.lsrk").write_text(source)
    run(laser,"build","native/line.lsrk","--owner","SesTransportLine","--lean","--release",
        "--emit-abi","native","--static-lib","libline.a")
    generated=(native/"line.rs").read_text()
    send=Path("transport/oracle/adapter/send.rs").read_text()
    with (dest/"session.rs").open("a") as out:
        out.write("\n"+generated[generated.index("pub mod host {"):]+send)
    # The checks installer hashes and links one archive. Keep the two
    # compiler products as distinct object files within that archive.
    recipe="create libjoined.a\naddlib libsession.a\naddlib libline.a\nsave\nend\n"
    subprocess.run(["ar","-M"],input=recipe,cwd=dest,text=True,check=True)
    (dest/"libjoined.a").replace(dest/"libsession.a")
    report["line_owner"]={"source":hashlib.sha256(source.encode()).hexdigest(),
                          "send":hashlib.sha256(send.encode()).hexdigest(),"archive":recipe.splitlines()}


def joined(groups,publish=None,*,build_only=False):
    """Compile the same graph in both modes. Keep test evidence separate."""
    laser=os.environ["LASER"]
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    report=dict(groups=groups,compiler_pin=os.environ["K_PIN"],commands=[],ok=False)
    with tempfile.TemporaryDirectory(prefix="ses_join_",dir=target) as tmp:
        dest=Path(tmp)
        def run(*cmd):
            report["commands"].append(shlex.join(cmd).replace(laser,"$LASER"))
            p=subprocess.run(cmd,cwd=dest,text=True,capture_output=True,env={**os.environ,"TMPDIR":tmp})
            if p.returncode:
                raise RuntimeError(report["commands"][-1]+"\n"+(p.stdout+p.stderr).replace(tmp,"$BUILD")[-4000:])
            return p.stdout
        try:
            if not groups:
                raise ValueError("no session K implementations found")
            if not build_only:
                shutil.copyfile("checks/oracle/wasm.js",dest/"wasm.js")
                report["shared"]=exercise(run,dest,laser)
                print("Cross-module record round trips",report["shared"]["tested"],flush=True)
            assemble(groups,dest,report)
            if not build_only:
                for arch in ("native64","wasm32"):
                    v=json.loads(run(laser,"verify","session.lsrk","--lean","--target="+arch,"--json"))
                    assert v["ok"] and v["lean_certify_ok"]
                    report[arch]=dict(approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"])
            run(laser,"build","session.lsrk","--lean","--release","--emit-abi",".","--static-lib","libsession.a")
            run(laser,"build","session.lsrk","--lean","--release","--target=wasm32","-o","session.wasm")
            if "transport" in groups:
                link_transport_owner(dest,run,laser,report)
            report["artifacts"]={name:(dest/name).stat().st_size for name in ("libsession.a","session.wasm")}
            if not all(report["artifacts"].values()):
                raise ValueError("empty session build artifact")
            if publish is not None:
                for name in ("session.rs","libsession.a"):
                    shutil.copyfile(dest/name,publish/name)
            report["ok"]=True
            print("Joined native64 and wasm32",groups,report["artifacts"],flush=True)
        except Exception as e:
            report["error"]=str(e).replace(str(dest),"$BUILD")
            print("Join failed",report["error"],flush=True)
    if not build_only:
        Path("joined.json").write_text(json.dumps(report,indent=2)+"\n")
    return report
