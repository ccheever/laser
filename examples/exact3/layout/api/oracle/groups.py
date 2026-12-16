"""Discover group outputs in dependency order. The joined build needs no Rust."""
import csv
import hashlib
import json
import lzma
import os
from pathlib import Path
import re
import subprocess
import shutil
import sys
import tempfile
from run import API, OUT, SOURCES, build, check_pin, provenance, source as read_source, verify


SESSION = ("projection.lsrk","boundary.lsrk","observation.lsrk","work.lsrk","journal.lsrk","roots.lsrk","shaping.lsrk","cold.lsrk")


def inventory():
    # Only the assigned writer publishes a coverage row. This manifest
    # also supplies line counts when building without a Rust source tree.
    with open("oracle/scope.tsv") as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    files={row["rust_path"]:row for row in rows}
    assert len(files)==len(rows)==61
    assert sum(int(row["rust_lines"]) for row in rows)==26366
    return files


def assignments():
    with open("GROUPS.tsv") as f:
        rows = csv.DictReader(f, delimiter="\t")
        assert rows.fieldnames == ["group","paths","needs","ready","state"]
        groups, files = [], set()
        for row in rows:
            name = row["group"]
            assert name not in groups and re.fullmatch("[a-z0-9_]+",name)
            assert row["ready"] in ("yes","no") and row["state"] in ("done","open","lead")
            if row["needs"] != "-":
                assert set(row["needs"].split(",")) <= set(groups), row
            groups.append(name)
            for path in row["paths"].split(","):
                assert path not in files and path == path.strip()
                files.add(path)
    assert files == set(inventory())
    return groups


def production(group, *, with_owners=False):
    # Flat consumers compile exactly SOURCES. Only the module join
    # stages the sibling dependencies required by the owner variants.
    # Local paths only. Explicit order supports nested directories.
    folder = Path(group)
    manifest = folder / "SOURCES"
    if manifest.exists():
        paths = [folder / s.strip() for s in manifest.read_text().splitlines()
                 if s.strip() and not s.lstrip().startswith("#")]
    else:
        paths = sorted(p for p in folder.rglob("*.lsrk")
                       if not {"oracle","tests","vendor","fixtures"} & set(p.parts)
                       and p.stem not in ("bench","test","tests") and not p.stem.startswith("test_")
                       and not p.stem.endswith("_tests"))
    if with_owners and group=="text":
        # These adapters supply the real named glyph writer and batch collector.
        for file in ("shape_abi", "line_abi", "adapter_ops", "delivery"):
            paths.append(folder/"oracle"/(file+".lsrk"))
    if with_owners and group=="tree":
        paths=[folder/"session.lsrk" if p.name=="portable.lsrk" else p for p in paths]
        for file in ("provider.lsrk","journal.lsrk","pages.lsrk","calcs.lsrk",
                     "transactions.lsrk","debug.lsrk"):
            if folder/file not in paths:
                paths.append(folder/file)
    if with_owners and group=="observe" and folder/"saved.lsrk" not in paths:
        paths.append(folder/"saved.lsrk")
    if with_owners and group=="jobs":
        # Stage the live-frame, service, cold and shaping clients.
        # link() merges the import headers before emitting any bodies.
        for file in (folder/"CONSUMERS").read_text().split():
            if folder/file not in paths:
                paths.append(folder/file)
    if with_owners and group=="txn":
        for owners in (folder/"owners", folder/"live"):
            for file in (owners/"SOURCES").read_text().split():
                if owners/file not in paths:
                    paths.append(owners/file)
    for path in paths:
        assert path.resolve().is_relative_to(folder.resolve()) and path.suffix==".lsrk" and path.is_file(),path
    return list(map(str, paths))


def shared_services():
    # Join the live services and the external reader implementations.
    # The published sibling check compiles their original import boundaries.
    names = ["glyph_hash", "line_holds", "inline_cache", "writes", "cold_context",
             "shape_dispatch", "paged_text", "style_debug",
             "resolved_text", "paragraph_loans", "engine_shaping", "run_pages", "corpus_style",
             "line_publication", "release_batches", "corpus_views", "corpus_session"]
    names.extend(Path("txn/live/SHARED").read_text().split())
    paths = []
    for name in dict.fromkeys(names):
        assert re.fullmatch(r"[a-z0-9_]+", name), name
        path = Path("shared") / (name + ".lsrk")
        assert path.is_file() and path.resolve().is_relative_to(Path("shared").resolve()), path
        paths.append(str(path))
    return paths


IMPORT=re.compile(r'^from "(\w+\.lsrk)" import (.+)$',re.M)


def imported_modules(source, folder):
    """List the staged siblings read by a test, including indirect imports."""
    pending = [name for name, _ in IMPORT.findall(source)]
    modules = set()
    while pending:
        path = folder / pending.pop()
        if path not in modules:
            modules.add(path)
            pending.extend(name for name, _ in IMPORT.findall(path.read_text()))
    return sorted(modules)


def _collect_names(path,text,declarations,calls):
    src=re.sub(r"//[^\n]*","",text)
    for symbol in re.findall(r"^(?:pub )?(?:fn|const|record|slab|sum|owner) +(\w+)",src,re.M):
        if symbol in declarations:
            raise ValueError(f"{symbol} defined in {path} and {declarations[symbol]}")
        declarations[symbol]=path
    calls.update(re.findall(r"\b((?:la_|lu_|base_|La[A-Z])\w*)\(",src))


def _check_names(declarations,calls):
    missing=sorted(calls-declarations.keys())
    if missing:
        raise ValueError(f"unresolved joined calls {missing}")
    return len(declarations)


def names(sources):
    """Check a flat entry as used by graph, scene, jobs and lists."""
    declarations={}
    calls=set()
    for path in sources:
        _collect_names(path,read_source(path),declarations,calls)
    return _check_names(declarations,calls)


def link(sources,folder):
    """Assemble one entry and preserve each imported sibling as a module."""
    from imports import consumer, modules
    assert sources[0]=="shared.lsrk"
    preamble,fields,public=modules(read_source(sources[0]))
    parts=[preamble]
    imports={}
    declarations={}
    calls=set()
    for path in sources:
        text=read_source(path)
        if path=="tree/undo.lsrk" and "tree/journal.lsrk" in sources:
            # Match tree's production join. The two reference loops
            # remain available to the independent shared replay.
            text,reference=text.split("// Parent reference loops.")
            assert reference.count("\nfn ")==2
        if path=="txn/restore.lsrk" and "tree/journal.lsrk" in sources:
            # The journal implementation takes the caller's editable
            # heap, unlike the read-only reference loop in the flat join.
            text=text.replace("la_simple_tree_restore_children(edit m:, h:,",
                              "la_simple_tree_restore_children(edit m:, edit h:,")
        if path=="tree/transactions.lsrk":
            # txn now moves the style out of the field save. Keep one live
            # hold when projecting the tree wire image in either direction.
            text=text.replace("var style=f.styles", "var style=row.saved.style")
            if "LaTxnNodeSave(fields:, leaf:)" in text:
                assert text.count("let fields=LaFieldSave(styles:,")==1, path
                text=text.replace("let fields=LaFieldSave(styles:,",
                                  "let fields=LaFieldSave(styles: la_style_empty(),")
                text=text.replace("LaTxnNodeSave(fields:, leaf:)",
                                  "LaTxnNodeSave(fields:, style: styles, leaf:)")
        # Disambiguate only the private helper in the generated entry.
        if path=="jobs/retirement.lsrk" and "shared/release_batches.lsrk" in sources:
            assert text.count("\nfn la_release_poll(")==1
            text=re.sub(r"\bla_release_poll\b","la_jobs_release_poll",text)
        if path=="lists/child_list.lsrk":
            text=re.sub(r"\bla_child_empty\b","la_list_empty_placement",text)
        if path=="oracle/storage/bookmarks.lsrk":
            # The portable group manifests omit both live view clients.
            imports.setdefault("bookmarks.lsrk",set()).update(
                ("LaOverlayCursor","la_overlay_begin","la_overlay_next"))
            text=text.replace("var cursor=", "var cursor: LaOverlayCursor=")
        for file,symbols in IMPORT.findall(text):
            # The joined entry already declares these records. Its exchange
            # import is generated from the entire body below. The independent
            # sibling tests retain the external consumer's original imports.
            if file=="exchange.lsrk" or "shared/"+file in sources:
                continue
            imports.setdefault(file,set()).update(symbols.split(", "))
        if path!=sources[0]:
            parts.append(IMPORT.sub("",text))
        _collect_names(path,text,declarations,calls)
    header=[]
    for file,symbols in imports.items():
        for symbol in symbols:
            if symbol in declarations:
                raise ValueError(f"{symbol} in both {file} and {declarations[symbol]}")
            declarations[symbol]=file
        header.append(f'from "{file}" import {", ".join(sorted(symbols))}')
    _check_names(declarations,calls)
    folder.mkdir(parents=True,exist_ok=True)
    dependencies={}
    portable="tree/portable.lsrk" in sources
    todo=list(imports.items())
    while todo:
        file,symbols=todo.pop()
        if file=="exchange.lsrk":
            # postings imports the same generated record closure as the entry.
            portable=False
            assert not symbols-set(public), (file, sorted(symbols-set(public)))
            continue
        assert re.fullmatch(r"\w+\.lsrk",file)
        path=Path("shared")/file
        text=path.read_text()
        published=set(re.findall(r"^pub (?:fn|record|const) (\w+)",text,re.M))
        assert not symbols-published,(file,sorted(symbols-published))
        if file not in dependencies:
            shutil.copyfile(path,folder/file)
            dependencies[file]=hashlib.sha256(path.read_bytes()).hexdigest()
            todo.extend((name,set(items.split(", "))) for name,items in IMPORT.findall(text))
    # Portable callers still consume the original generated fields module.
    # The session entry needs that filename for the handwritten journal.
    sibling=folder/("fields.lsrk" if portable and "fields.lsrk" not in dependencies else "exchange.lsrk")
    sibling.write_text(fields)
    body="\n".join(header+parts)
    assert body.count("\nfn lu_product(")==1
    body=body.replace("\nfn lu_product(","\n@export_abi\nfn lu_product(")
    joined=folder/"combined.lsrk"
    joined.write_text(consumer(body,fields,module=sibling.name))
    return {"symbols":len(declarations),"siblings":dependencies,
            "sha256":hashlib.sha256(joined.read_bytes()).hexdigest(),
            "record_module":{"path":sibling.name,"records":len(public),
                             "sha256":hashlib.sha256(sibling.read_bytes()).hexdigest()}}


def coverage_summary():
    """Report one claim per assigned path, counting absent groups as untouched."""
    rows=inventory()
    for row in rows.values():
        row.update(status="untouched",rung="0")
    with open("GROUPS.tsv") as f:
        groups=list(csv.DictReader(f, delimiter="\t"))
    inputs=[]
    for group in groups:
        path=(Path(".") if group["group"]=="core" else Path(group["group"]))/"coverage.csv"
        if not path.is_file() and group["group"]!="core":
            continue
        inputs.append(str(path))
        owned=set(group["paths"].split(","))
        seen=set()
        with path.open() as f:
            for claim in csv.DictReader(f):
                name=claim["rust_path"]
                assert name in owned and name not in seen,(path,name)
                # Some ledgers use wc -l, others include the trailing
                # empty segment. Keep the brief's count for totals.
                lines=int(rows[name]["rust_lines"])
                assert int(claim["rust_lines"]) in (lines,lines-1),(path,name)
                assert claim["kind"]==rows[name]["kind"],(path,name)
                assert claim["rung"] in ("0","1","2","3","4"),(path,name)
                seen.add(name)
                rows[name].update(status=claim["status"],rung=claim["rung"])
        if group["group"]=="core":
            assert seen==owned
    counts={}
    for claim in rows.values():
        level=counts.setdefault(claim["rung"],{})
        entry=level.setdefault(claim["status"],{"files":0,"lines":0})
        entry["files"]+=1
        entry["lines"]+=int(claim["rust_lines"])
    return {"inputs":inputs,"by_rung":dict(sorted(counts.items())),
            "by_path":{p:[r["status"],int(r["rung"])] for p,r in rows.items()}}


def group_counts(report):
    """Keep the counts from each writer's own evidence format."""
    second=report.get("rung2",{})
    third=report.get("rung3",{})
    result={}
    for label in ("test","tests","laser_test","graph"):
        check=second.get(label)
        if isinstance(check,dict) and "passed" in check:
            result[label]={k:check[k] for k in ("passed","failed","arms") if k in check}
    if "passed" in second and "arms" in second:
        result["test"]={k:second[k] for k in ("passed","failed","arms") if k in second}
    for key in ("batches","private","vectors","mutations_rejected","mutations_refused"):
        count=second.get(key,report.get(key))
        if isinstance(count,int):
            result[key]=count
    if isinstance(third,list):
        result["suites"]=third
    elif "suites" in third:
        result["suites"]=third["suites"]
    if isinstance(second.get("mutations"),(list,dict)) and "mutations_rejected" not in result:
        result["mutations"]=len(second["mutations"])
    if "mutants_refused" in second:
        result["mutants_refused"]=second["mutants_refused"]
    return result


# Some group checks write their report only under CARGO_TARGET_DIR.
# Keep the previous report intact and never count it as a new result.
TARGET_REPORTS={"lengths":"layout-lengths","text":"text","tree":"layout-tree","leaf":"leaf","txn":"txn"}


def file_version(path):
    if path is None or not path.is_file():
        return None
    info=path.stat()
    return info.st_ino,info.st_size,info.st_mtime_ns,info.st_ctime_ns


def check_group(tree,group,entry):
    report=tree/group/"evidence.json"
    report.unlink(missing_ok=True)
    target=OUT.parent/TARGET_REPORTS[group]/"evidence.json" if group in TARGET_REPORTS else None
    before=file_version(target)
    proc=subprocess.run(["bash","./check.sh"],cwd=tree/group)
    entry["status"]=proc.returncode
    if not report.is_file() and target and file_version(target)!=before:
        report=target
    if report.is_file():
        shutil.copyfile(report,OUT/(group+"-evidence.json"))
        data=json.loads(report.read_text())
        entry["counts"]=group_counts(data)
        entry["evidence_sha256"]=hashlib.sha256(report.read_bytes()).hexdigest()
    else:
        entry["evidence"]="no fresh report"
    if group=="jobs" and proc.returncode==0:
        # Keep the independent suite and also check the public borrowed set
        # on its actual generated bindings in the disposable Rust workspace.
        probe=subprocess.run([sys.executable,"-B","oracle/adapter/bookmark.py"],cwd=tree)
        entry["bookmark_probe_status"]=probe.returncode
        if probe.returncode:
            entry["status"]=probe.returncode
            return probe.returncode
    return proc.returncode


def combined(evidence, check_groups=True, checkpoint=None, *, build_only=False):
    from vendor import check as vendor_check
    groups = assignments()
    sources = list(SOURCES)
    result = evidence["combined"] = {"groups":{}, "sources":sources, "targets":{}}
    result["base"]=vendor_check()
    result["reported_coverage"]=coverage_summary()
    failures = result["failed_groups"] = []
    for group in groups:
        if group == "core":
            continue
        files = production(group, with_owners=True)
        if group=="txn":
            live=next(i for i,file in enumerate(files) if file.startswith("txn/live/"))
            sources.extend(files[:live])
            sources.extend(shared_services())
            sources.extend(files[live:])
        else:
            sources.extend(files)
        command = Path(group) / "check.sh"
        if not (files or command.exists()):
            continue
        entry = result["groups"][group] = {"files":len(files)}
        if check_groups:
            if command.exists():
                print("checking",group,flush=True)
                entry["command"] = str(command)
                # A group writes its own evidence.json. Run unchanged
                # from a scratch copy to preserve each writer's checkout.
                with tempfile.TemporaryDirectory(prefix="group-", dir=OUT) as tmp:
                    tree=Path(tmp)/"api"
                    def skip(directory, files):
                        return [name for name in files
                                if name in (".git","__pycache__") or
                                (Path(directory)/name).resolve()==OUT]
                    shutil.copytree(API,tree,ignore=skip,symlinks=True)
                    if check_group(tree,group,entry):
                        failures.append(group)
            else:
                entry["status"]="no group check yet"
            if checkpoint:
                checkpoint(evidence)
                check_pin(evidence)
    # Session operations consume the four service interfaces after
    # every group's production definitions have been joined.
    sources.append("oracle/storage/bookmarks.lsrk")
    sources.extend(SESSION)
    assert len(set(sources))==len(sources)
    result.update(link(sources,OUT))
    joined=OUT/"combined.lsrk"
    result["commands"]=[
        "laser verify combined.lsrk --target={native64,wasm32} --lean --json",
        "laser build combined.lsrk --target=native64 --release --lean --static-lib libcombined.a --json",
        "laser build combined.lsrk --target=wasm32 --release --lean -o combined.wasm --json"]
    for target,flags in [("native64",["--static-lib",OUT/"libcombined.a"]),("wasm32",["-o",OUT/"combined.wasm"])]:
        result["targets"][target]=verify(joined,target)
        build(joined,target,flags)
    module=OUT/"combined.wasm"
    result["unit_product"]="core/product.lsrk"
    result["wasm"]={"bytes":module.stat().st_size,
                    "clang_flags":["-mbulk-memory"] if os.environ.get("LA_WASM_CLANG") else []}
    if build_only:
        # The integration build ends at the two Lean-checked artifacts.
        # Only joined and the full gate execute the consumer replays.
        return
    # Load the linked module with no runtime and exercise its wide multiply.
    probe=json.loads(subprocess.check_output(["node","oracle/product.mjs",module],text=True))
    print("joined wasm32 products",probe["products"],"imports",probe["imports"],flush=True)
    result["commands"].append("node oracle/product.mjs combined.wasm")
    from storage.typed import replay
    result["accepted_roots"]=replay(module)
    result["commands"].append("node oracle/accepted.mjs combined.wasm typed.bin")
    print("joined wasm32 accepted roots",result["accepted_roots"],flush=True)
    from seams import check as check_seams
    result["shared"]=check_seams(check_stock=check_groups)
    result["commands"].append("python3 -B oracle/seams.py")
    result["wasm"].update(probe)
    if checkpoint:
        checkpoint(evidence)


if __name__=="__main__":
    replay=sys.argv[1:]==["--replay"]
    assert replay or len(sys.argv)==1
    report={**provenance(),"groups_checked":False,"replay":replay}
    check_pin(report)
    combined(report,check_groups=False,build_only=not replay)
    if replay:
        from peers import check
        # The fast join works without the Rust checkout. The full
        # gate separately regenerates and compares this exact stream.
        wire=OUT/"combined-cases.bin"
        with lzma.open("oracle/vectors.xz","rb") as source,wire.open("wb") as target:
            shutil.copyfileobj(source,target)
        check(wire,report["combined"])
    check_pin(report)
    report["joined_passed"]=True
    (OUT/"combined.json").write_text(json.dumps(report,indent=2)+"\n")
