"""Audit the writer partition, join session K and run every landed group's check."""
import csv
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
from combined import joined, sync_check_provider, sync_jobs_provider


def plan():
    with open("GROUPS.tsv") as f:
        rows=csv.DictReader(f,delimiter="\t")
        assert rows.fieldnames==["group","paths","needs","ready","state"]
        return {r["group"]:r for r in rows}


def inventory(rows):
    tree=Path(os.environ["RUST_TREE"])
    sources={str(p.relative_to(tree)):p.read_bytes().count(b"\n")
             for d in ["src","tests"] for p in (tree/"session"/d).rglob("*.rs")}
    assigned=set()
    groups={}
    for name,row in rows.items():
        assert re.fullmatch("[a-z0-9_]+",name) and name not in groups
        assert row["ready"] in ("yes","no") and row["state"] in ("lead","done","open")
        assert row["needs"]=="-" or set(row["needs"].split(","))<=groups.keys()
        files=row["paths"].split(",")
        assert len(set(files))==len(files) and assigned.isdisjoint(files)
        assigned.update(files)
        groups[name]=dict(state=row["state"],files=len(files),lines=sum(sources[p] for p in files))
    assert assigned==sources.keys()
    return dict(files=len(sources),lines=sum(sources.values()),groups=groups,
                host=platform.platform(),compiler_pin=os.environ["K_PIN"],rust_pin=os.environ["EXACT3_PIN"],
                rustc=subprocess.check_output(["rustc","--version"],text=True).strip())


def read_group(name,row,group,evidence=None):
    path=group/"coverage.csv"
    if evidence is None:
        evidence=group/"evidence.json"
    data=json.loads(evidence.read_text())
    coverage=list(csv.DictReader(path.read_text().splitlines()))
    assert sorted(item["rust_path"] for item in coverage)==sorted(row["paths"].split(","))
    for item in coverage:
        f=Path(os.environ["RUST_TREE"])/item["rust_path"]
        assert int(item["rust_lines"])==f.read_bytes().count(b"\n"), f
    stats=dict(path=f"{name}/evidence.json",sha256=hashlib.sha256(evidence.read_bytes()).hexdigest(),
               command=f"./{name}/check.sh",rungs=Counter(item["rung"] for item in coverage),
               status=Counter(item["status"] for item in coverage))
    lines=Counter()
    for item in coverage:
        assert item["rung"] in ("0","1","2","3","4")
        lines[item["rung"]]+=int(item["rust_lines"])
    stats["rust_lines_by_rung"]=lines
    if name in ("checks","sources","jobs","editing"):
        assert data["compiler_pin"]==os.environ["K_PIN"]
        assert data["rust_pin"]==os.environ["EXACT3_PIN"]
        stats.update(rung1=data["rung1"],rung2={k:v for k,v in data["rung2"].items() if k not in ("commands","rejected")},
                     seeds_rejected=len(data["rung2"]["rejected"]))
    if name=="commands":
        assert data["compiler_pin"]==os.environ["K_PIN"] and data["rust_pin"]==os.environ["EXACT3_PIN"]
        assert data["rung2"]["passed"]==data["rung2"]["wasm"]>0
        assert set(data["rung2"]["arms"])=={"native-o3","native-asan-ubsan","pilot"}
        controls=data["controls"]
        assert controls["early_returns_refused"]==controls["substitutions_refused"]==len(controls["entries"])>0
        stats.update(rung1=data["rung1"],rung2=data["rung2"],vectors=data["vectors"],controls=controls,
                     seeds_rejected=sum(r["refused"] for r in data["mutations"].values()),
                     seeds_sampled=sum(r["sampled"] for r in data["mutations"].values()),
                     package_parity=data["package_parity"],rung3_passed=data["rung3_passed"])
    if name=="transport":
        assert data["compiler_pin"]==os.environ["K_PIN"] and data["rust_pin"]==os.environ["EXACT3_PIN"]
        port=data["rung2"]
        stats.update(lean={key:data["rung1"][key] for key in ("native64","wasm32")},
                     passed=port["passed"],wasm=port["wasm"],calls=port["harvest"]["calls"],
                     captured=port["capture_replay"],seeds_rejected=len(port["rejected"]),
                     binding_faults=len(data["stock"]["binding_faults"]))
        stats["rung3"]={pkg:{key:value for key,value in data["rung3"][pkg].items()
                if key in ("exit","passed","failed","ignored","only_with_k","only_in_stock")}
                for pkg in ("exact-session","exact-session-host-engine","transport","leases_ignored","registry")}
    if name=="carriers":
        assert data["compiler_pin"]==os.environ["K_PIN"] and data["rust_pin"]==os.environ["EXACT3_PIN"]
        stats.update(lean={key:data["rung1"][key] for key in ("native64","wasm32")},
                     passed=data["rung2"]["passed"],seeds_rejected=len(data["rung2"]["rejected"]),
                     wasm=data["rung2"]["wasm"],generated=data["rung2"]["generated"])
        if "integrated" in data:
            stats["integrated"]=data["integrated"]
            stats["rung3"]={pkg:{key:value for key,value in data["rung3"][pkg].items()
                if key in ("exit","matches","only_with_k","only_in_stock")}
                for pkg in ("public","exact-session","exact-engine-js-carrier","caltrain","hourly")}
    if name=="archive":
        assert data["compiler_pin"]==os.environ["K_PIN"] and data["rust_pin"]==os.environ["EXACT3_PIN"]
        stats.update(lean={key:data["rung1"][key] for key in ("approved","residual")},
                     passed=data["rung2"]["tests"],seeds_rejected=len(data["rung2"]["rejected"]),
                     wasm=data["wasm32"]["passed"],generated=data["rung2"]["generated"])
        if "pool_stress" in data["rung3"]:
            stats["pool_stress"]=data["rung3"]["pool_stress"]
        stats["rung3"]={pkg:{key:data["rung3"][pkg][key] for key in
            ("passed","failed","ignored","only_with_k","only_in_stock")}
            for pkg in ("exact-session","exact-session-host-engine")}
    if name=="waits":
        assert data["compiler"]==os.environ["K_PIN"] and data["exact3"]==os.environ["EXACT3_PIN"]
        portable=data["rung2"]["portable"]
        if "recorded" in data["rung2"]["mutations"]:
            stats.update(command="python3 ../oracle/wait_replay.py (in staged waits)",
                         sample=data["rung2"]["mutations"]["recorded"])
        stats.update(lean=portable["lean"],tests=portable["tests"],
                     mutations=data["rung2"]["mutations"]["files"],
                     vectors=data["rung2"]["native"]["native"],
                     rung3={key:data["rung3"][key] for key in
                            ("passed","failed","ignored","new_failures","missing_stock_failures")})
    if name=="checks":
        stats["adapter_groups"]=data["rung3"].get("joined_groups",["checks"])
        for phase in ["stock","rung3"]:
            stats[phase]={pkg:{k:v for k,v in result.items()
                if k in ("passed","failed","ignored","exit","only_with_k","only_in_stock","pinned_cases")}
                for pkg,result in data[phase].items() if isinstance(result,dict)}
    return stats


def prepare(name,library):
    # Other groups own their evidence. Reproduce in a separate scratch
    # directory and preserve the original bytes for the next merge.
    if name=="editing" and plan()[name]["state"]=="lead":
        return Path(name)
    # A formerly lead-owned group reads the sibling adapters and helpers
    # by relative path. Give it its own scratch root, including the
    # helpers, so no invoked check can update another writer's evidence.
    legacy=name in ("checks","sources","jobs","editing")
    root=library/("copy_"+name)/"exact3/session"
    root.mkdir(exist_ok=True,parents=True)
    shutil.copyfile("types.lsrk",root/"types.lsrk")
    helpers={
        "commands": ("oracle","checks"),
        "selection": ("oracle","checks"),
        "resident": ("oracle","checks","waits","api","shared"),
        "transport": ("shared",),
        "carriers": ("shared",),
        "history": ("oracle","checks"),
        "host_edits": ("checks","host","editing","jobs","oracle","shared"),
        "origin": ("carriers","transport"),
        "driver": ("checks","shared","oracle"),
        "launch": ("checks","shared","oracle"),
        "inspect": ("checks","shared","oracle","archive","transport"),
        "hosting": ("checks","shared","oracle","waits","carriers","host_edits"),
    }
    siblings=("oracle","shared","checks","sources","jobs","editing","archive","transport","host") if legacy else helpers.get(name,())
    for sibling in siblings:
        if sibling!=name and Path(sibling).is_dir():
            shutil.copytree(sibling,root/sibling,symlinks=True)
    if name=="resident":
        shutil.copyfile("registry_join.lsrk",root/"registry_join.lsrk")
    if name=="origin":
        # The isolated origin test was published against two providers
        # at aa4e82d684. Pin those exact files independently of its
        # own copy. The joined library uses today's transport scanner.
        pinned={"transport/directories.lsrk":"a462c710f98248b13019f14bd308305dbdf0ef623a4af063fbb5938ea442cb9a",
                "carriers/startup.lsrk":"b42b43b1c26a982e3d1a570229ef230ac466e4bffb27ef2e25d0c2382f214479"}
        for path,digest in pinned.items():
            published=Path(name,"vendor/session",Path(path).name)
            if hashlib.sha256(published.read_bytes()).hexdigest()==digest:
                shutil.copyfile(published,root/path)
    if name=="hosting" and "ses_host_argument(rows:,count: rows.len,index:)" in Path(name,"tables.lsrk").read_text():
        # The standalone table mutation archive binds the exact
        # checkpoint reader at aa4e82d684, before the point API.
        shutil.copyfile("vendor/session/host_edits/lookup.lsrk",root/"host_edits/lookup.lsrk")
    # Archive queries this sibling to report the browser already exposed
    # by execute(). Stage just the helper beside the group in scratch.
    if name=="archive":
        if Path("archive/resident.lsrk").exists():
            (root/"shared").mkdir(exist_ok=True)
            for provider in ("source_path","spill_handle","borrows","abandoned"):
                module=Path("shared",provider+".lsrk")
                shutil.copyfile(module,root/module)
        helper=Path("checks/oracle/adapter/browser.py")
        (root/helper.parent).mkdir(exist_ok=True,parents=True)
        shutil.copyfile(helper,root/helper)
    for item in Path("..").iterdir():
        if item.name!="session" and not (root.parent/item.name).exists():
            (root.parent/item.name).symlink_to(item.resolve())
    group=Path(shutil.copytree(name,root/name,symlinks=True))
    if name=="checks":
        sync_check_provider(group)
    if name=="jobs":
        sync_jobs_provider(group)
    if name=="inspect" and not (group/"oracle/vectors.jsonl").exists():
        shutil.copyfile("oracle/runs/inspect-vectors.jsonl",group/"oracle/vectors.jsonl")
    return group


def group_env(name):
    env=os.environ.copy()
    env.pop("SES_JOINED",None)
    env["SES_INDEX_PIN"]=env["K_PIN"]
    if name not in ("checks","sources","jobs","editing","commands"):
        # These writers use the parent of the group target as the
        # socket directory. Keep it as short as the lead Cargo target.
        out=Path(env["CARGO_TARGET_DIR"]).resolve()/("ses_"+name)
        if name=="transport":
            out=out.parent.parent/"transport_target"
        out.mkdir(exist_ok=True,parents=True)
        env["CARGO_TARGET_DIR"]=str(out)
    return env


def command_adapter(group):
    """Extend only the scratch installer for the joined library."""
    if group.resolve()==Path("checks").resolve():
        raise ValueError("the published checks installer is read-only")
    module=group/"oracle/adapter/__init__.py"
    source=module.read_text()
    marker='            report["joined_groups"]=["checks","archive","sources","jobs","editing"]'
    if source.count(marker)!=1:
        raise ValueError("expected one joined adapter list")
    for folder in ("commands","cli"):
        adapter=Path(folder,"oracle/adapter")
        shutil.copytree(adapter,group.parent/adapter)
    path=Path("oracle/cli_join.py")
    (group.parent/path).parent.mkdir(exist_ok=True)
    shutil.copyfile(path,group.parent/path)
    module.write_text(source.replace(marker,marker+"""
            report["command_bodies"]=runpy.run_path("../oracle/cli_join.py")["install"](tree)
            report["joined_groups"].append("commands")"""))


def execute(name,group,library,build):
    path=group/"evidence.json"
    implementations=build["groups"]
    env=group_env(name)
    live=path
    if name=="transport":
        live=Path(env["CARGO_TARGET_DIR"])/"transport_k/evidence.json"
    prev=live.stat().st_mtime_ns if live.exists() else None
    if name=="carriers":
        from typescript import configure
        env.update(CARGO_PROFILE_DEV_DEBUG="0",CARGO_PROFILE_TEST_DEBUG="0")
        configure(env,library)
    if name in ("archive","waits","carriers"):
        # Share an unmodified stock control with the same browser
        # dependency as the lead. Only the scratch tree gets a link.
        browser=runpy.run_path("checks/oracle/adapter/browser.py")
        tree=Path(env["RUST_TREE"])
        if browser["cached"](tree):
            control=library/"stock"
            if not control.exists():
                shutil.copytree(tree,control,symlinks=True,
                    ignore=shutil.ignore_patterns(".git","target"))
                browser["browser"](control)
            env["RUST_TREE"]=str(control)
    if name=="checks" and build["ok"] and all(n in implementations for n in ("archive","sources","jobs","editing")):
        env["SES_JOINED"]=str(library)
        if "commands" in implementations and Path("commands/oracle/adapter/install.py").is_file():
            command_adapter(group)
        if "transport" in implementations:
            env["SES_TRANSPORT"]="1"
    print("Checking",name,flush=True)
    from wait_replay import FROZEN,inputs
    if name=="waits" and inputs(group)==FROZEN:
        runner=Path("oracle/wait_replay.py").resolve()
        status=subprocess.call([sys.executable,str(runner)],env=env,cwd=group)
    else:
        status=subprocess.call([str((group/"check.sh").resolve())],env=env)
    if not live.is_file() or live.stat().st_mtime_ns==prev:
        raise RuntimeError(f"no new group evidence at {live}")
    if live!=path:
        if group.resolve()==Path(name).resolve():
            raise ValueError("the published group evidence is read-only")
        shutil.copyfile(live,path)
    if name=="carriers":
        from children import summaries
        summaries(Path(env["CARGO_TARGET_DIR"]),path)
    return status


def observe(name,row,group,prior=None):
    published=Path(name,"evidence.json")
    rerun=Path("oracle/runs",name+".json")
    if group!=Path(name):
        path=group/"evidence.json"
        stats=read_group(name,row,group)
        if published.exists() and path.read_bytes()==published.read_bytes():
            return stats
        rerun.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(path,rerun)
    elif (prior and "reproduced_sha256" in prior and published.exists()
          and hashlib.sha256(published.read_bytes()).hexdigest()==prior.get("sha256")):
        stats=read_group(name,row,group,rerun)
        if stats["sha256"]!=prior["reproduced_sha256"]:
            raise ValueError(f"{rerun} differs from the last run")
    else:
        return read_group(name,row,group)
    stats["reproduced_sha256"]=stats.pop("sha256")
    stats["reproduced_path"]=str(rerun)
    if published.exists():
        stats["sha256"]=hashlib.sha256(published.read_bytes()).hexdigest()
    return stats


def validated_suite(build,suite):
    if not build["ok"] or any(build[k]!=suite[k] for k in ("compiler_pin","sha256","inputs","modules")):
        raise ValueError("the joined library differs from the replay")
    if (list(suite["cases"])!=["shared",*build["groups"]] or not all(n>0 for n in suite["cases"].values())
            or sum(suite["cases"].values())!=suite["passed"] or suite["wasm"]!=suite["passed"]
            or set(suite["arms"])!={"native-o3","native-asan-ubsan","pilot"}):
        raise ValueError("incomplete joined replay")
    if any(suite[k]!=suite["passed"]-suite["cases"]["shared"] for k in ("group_wasm","group_passed")):
        raise ValueError("the group and shared counts disagree")
    return {k:suite[k] for k in ("cases","passed","arms","wasm","group_wasm","group_passed","shared","replay_sha256")}


def validated_shared(suite):
    record=Path("shared/evidence.json")
    if hashlib.sha256(record.read_bytes()).hexdigest()!=suite["shared"]:
        raise ValueError("shared replay evidence changed")
    result=json.loads(record.read_text())
    root=record.parent
    api=runpy.run_path(str(root/"check.py"))
    tests=api["tests"](root)
    consumer=api["imports"](root,tests)+tests
    inputs={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
            for p in [Path("types.lsrk"),*root.glob("*.lsrk"),*api["base_files"](root)]}
    if (result["compiler_pin"]!=suite["compiler_pin"] or result["inputs"]!=inputs
        or result["consumer"]!=hashlib.sha256(consumer.encode()).hexdigest()
        or result["passed"]!=suite["cases"]["shared"] or result["wasm"]!=result["passed"]
        or set(result["arms"])!=set(suite["arms"])):
        raise ValueError("shared consumer or provider mismatch")


def check(rows,mode,library):
    landed=[name for name in rows if Path(name).is_dir()]
    implementations=[name for name in landed if Path(name,"sources.order").exists()
                     or any(Path(name).glob("*.lsrk"))]
    if mode=="build":
        return joined(implementations,build_only=True)["ok"]
    if mode=="providers":
        return subprocess.call([sys.executable,"oracle/test_providers.py"])==0
    if mode=="shared":
        return subprocess.call(["./shared/check.sh"])==0
    if mode=="joined":
        return joined(implementations)["ok"]
    if mode in ("replay","k-only","seam"):
        from suite import replay
        return bool(replay(implementations,mode!="replay",mode=="seam")["passed"])
    if mode=="bench":
        results=[]
        for name in implementations:
            if name not in ("checks","sources") and not Path(name,"bench.json").exists():
                print(name,"has no published benchmark yet",flush=True)
                continue
            group=prepare(name,library)
            results.append(subprocess.call([str((group/"check.sh").resolve()),"bench"],
                                           env=group_env(name)))
        return bool(results) and not any(results)
    assert mode in ("all","--collect")
    previous={}
    if mode=="--collect" and Path("evidence.json").exists():
        previous=json.loads(Path("evidence.json").read_text())
    summary=inventory(rows)
    print(summary["files"],"files,",summary["lines"],"lines,",len(rows),"groups",flush=True)
    build=joined(implementations,library) if mode=="all" else json.loads(Path("joined.json").read_text())
    assert build["groups"]==implementations and build["compiler_pin"]==os.environ["K_PIN"]
    summary["joined"]={k:v for k,v in build.items() if k not in ("commands","inputs","modules")}
    ok=build["ok"]
    if ok:
        from suite import replay
        try:
            suite=replay(implementations,True) if mode=="all" else json.loads(Path("suite.json").read_text())
            validated_shared(suite)
            summary["joined_suite"]=validated_suite(build,suite)
        except (OSError,ValueError,AssertionError,KeyError,RuntimeError,subprocess.CalledProcessError) as error:
            summary["joined_suite"]={"error":str(error) or "joined replay failed"}
            print("Joined replay failed",repr(error),flush=True)
            ok=False
    if mode=="all":
        for task in ("test_providers","test_outcome","test_seams"):
            status=subprocess.call([sys.executable,f"oracle/{task}.py"])
            summary.setdefault("interop",{})[task]=status
            ok=ok and not status
    totals=Counter()
    lines=Counter()
    for name,row in rows.items():
        entry=summary["groups"][name]
        if name not in landed:
            totals["0"]+=entry["files"]
            lines["0"]+=entry["lines"]
            continue
        try:
            if name not in implementations and not Path(name,"check.sh").exists():
                entry["pending"]="interface only, no K source or check.sh"
                totals["0"]+=entry["files"]
                lines["0"]+=entry["lines"]
                print(name,entry["pending"],flush=True)
                continue
            group=prepare(name,library) if mode=="all" else Path(name)
            if mode=="all":
                entry["exit"]=execute(name,group,library,build)
                ok=ok and not entry["exit"]
            earlier=previous.get("groups",{}).get(name,{})
            prior=previous.get("lead",{}) if name=="checks" else earlier.get("evidence",{})
            stats=observe(name,row,group,prior)
            if mode=="--collect":
                if "exit" in earlier and prior.get("sha256")==stats["sha256"]:
                    entry["exit"]=earlier["exit"]
                    ok=ok and not entry["exit"]
                else:
                    ok=False
            if name=="checks":
                summary["lead"]=stats
                print(json.dumps(stats["rung3"],indent=2))
            else:
                entry["evidence"]=stats
            totals.update(stats["rungs"])
            lines.update(stats["rust_lines_by_rung"])
        except (OSError,ValueError,AssertionError,KeyError,RuntimeError) as e:
            entry["error"]=str(e) or "group inventory or evidence mismatch"
            print(name,entry["error"],flush=True)
            totals["0"]+=entry["files"]
            lines["0"]+=entry["lines"]
            ok=False
    assert sum(totals.values())==summary["files"] and sum(lines.values())==summary["lines"]
    summary["rungs"]=totals
    summary["rust_lines_by_rung"]=lines
    summary["crate_rung3"]=False
    Path("evidence.json").write_text(json.dumps(summary,indent=2)+"\n")
    return ok


if __name__=="__main__":
    with tempfile.TemporaryDirectory(prefix="ses_lib_",dir=os.environ["CARGO_TARGET_DIR"]) as lib:
        raise SystemExit(0 if check(plan(),sys.argv[1] if len(sys.argv)>1 else "all",Path(lib)) else 1)
