import shutil, hashlib, json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path

import base_snapshot

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
laser = os.environ["LASER"]
work = Path(tempfile.mkdtemp(dir=target, prefix="grid-"))
os.environ["GRID_REF"] = str(rust / "layout/grid")
evidence = dict(rust=os.environ.get("EXACT3_PIN"), compiler=os.environ.get("K_PIN"),
                host=platform.platform(), commands=[], rung3=None)

def run(*args, cwd=root, reject=False, **kw):
    args = list(map(str, args))
    testing=args[:2]==[laser,'test']
    if testing and '--native-timeout-ms' not in args:
        args.extend(['--native-timeout-ms','3600000'])
    cmd = shlex.join(args).replace(str(work), "$WORK").replace(laser, "$LASER").replace(str(target), "$CARGO_TARGET_DIR").replace(str(root), "$GRID").replace(str(rust), "$RUST_TREE")
    evidence["commands"].append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, **kw)
    if (p.returncode != 0) != reject:
        print(p.stdout[-3000:])
        raise RuntimeError(cmd)
    if testing:
        from test_entries import validate_grid_report
        paths=[p for p in args[2:] if p.endswith('.lsrk')]
        assert paths and '--json' in args
        validate_grid_report(p.stdout,paths,reject)
    return p.stdout

def harness(bench=False):
    crates=["exact-layout-grid"]
    if bench:
        crates.append("exact-layout-block")
    packages=[arg for crate in crates for arg in ("-p",crate)]
    evidence["rustc"]=run("rustc","--version",cwd=rust).strip()
    pin="GRID_COMPILER_COMMIT" if os.environ.get("GRID_COMPILER_COMMIT") else "K_PIN"
    if os.environ.get(pin):
        evidence["compiler"]=run("printenv",pin).strip()
        assert re.fullmatch("[a-f0-9]{40}",evidence["compiler"])
    if os.environ.get("EXACT3_PIN"):
        evidence["rust"]=run("printenv","EXACT3_PIN").strip()
    # A sibling benchmark can select a different LTO profile. Cargo gives
    # its top-level rlib the same path, even though its dependencies differ.
    raw = run("cargo", "build", "--offline", "--locked", "--release",
              "--target-dir", work/"reference-release", *packages,
              "--message-format=json", cwd=rust)
    deps = {}
    for line in raw.splitlines():
        if line.startswith("{"):
            for f in json.loads(line).get("filenames", []):
                if f.endswith(".rlib"):
                    deps[Path(f).stem[3:].split("-")[0]] = Path(f)
    return ["--edition=2021", "-O", "-Cpanic=abort", "-Clto=thin", *["-Ldependency="+str(d) for d in sorted({f.parent for f in deps.values()})],
            *["--extern="+n+"="+str(deps[n]) for n in ["exact_layout"]+[c.replace("-","_") for c in crates]]]


from replay import fixtures, replay

def source():
    base=base_snapshot.directory
    text=(base/'text.lsrk').read_text().split('// Case data')[0]
    num=(base/'number.lsrk').read_text()
    text+='\n@export_abi\npub fn base_integer'+num.split('pub fn base_integer')[1].split('@export_abi')[0]
    text+=Path('shared.lsrk').read_text()
    for name in ['identifier','table','template','area','resolve','edge','query','debug']:
        text+='\n'+Path('names',name+'.lsrk').read_text().replace('from "shared.lsrk" import GdLine','')
    return text

def harvest(flags):
    fixtures(work)
    run("rustc", root/"oracle/harvest.rs", *flags, "-o", work/"harvest", cwd=rust)
    raw = run(work/"harvest")
    (root/"oracle/vectors.tsv").write_text(raw)
    rows = raw.splitlines()
    suite = list(replay(rows))
    print(len(rows),len(suite),flush=True)
    return rows,suite

def differentials(rows, suite):
    src = work/"replay.lsrk"
    src.write_text(source()+Path("oracle/private.lsrk").read_text()+"\n".join(suite))
    result = json.loads(run(laser, "test", src, "--json"))
    assert result["ok"] and result["passed"] == len(suite)+Path("oracle/private.lsrk").read_text().count("pub fn test_gd_")
    print(result, flush=True)
    return dict(vectors=sum(not row.startswith("case\t") for row in rows),
                fixtures=7, tests=result["passed"], arms=result["arms"],
                vector_sha256=hashlib.sha256(Path('oracle/vectors.tsv').read_bytes()).hexdigest())

def mutations(suite):
    rejected=[]
    src=work/"mutant.lsrk"
    prod=source()
    helpers=Path("oracle/private.lsrk").read_text().replace("pub fn test_gd_", "fn gd_private_")
    for row in Path("oracle/mutations.tsv").read_text().splitlines():
        name,old,new=row.split("\t")
        test=next(code for code in suite if "_"+name in code.splitlines()[0])
        assert prod.count(old)==1,old
        src.write_text(prod.replace(old,new)+helpers+test)
        raw=run(laser,"test",src,"--json",reject=True)
        assert json.loads(raw)["failed"]==1,raw
        print("Rejected",name,old,flush=True)
        rejected.append(row)
    return rejected

def build():
    abi=work/"abi"
    src=work/"names.lsrk"
    src.write_text(source()+Path("names/owner.lsrk").read_text())
    if shutil.which("llvm-ar"):
        (work/"ar").symlink_to(shutil.which("llvm-ar"))
        os.environ["PATH"]=str(work)+os.pathsep+os.environ["PATH"]
    proof=json.loads(run(laser,"build",src,"--owner","GdNames","--lean","--release",
                         "--emit-abi",abi,"--static-lib",abi/"libgd.a","--json"))
    assert proof["verification_mode"]=="lean4"
    sites=proof["lean_ir"]
    evidence["rung1"]=dict(approved=sites["approved"],residual=sites["total"]-sites["approved"],
                           owner=proof["owner"],source_sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    print(evidence["rung1"],flush=True)
    return abi

def native_checks(abi,flags):
    for f in ["shared.lsrk","names/edge.lsrk","oracle/imports.lsrk"]:
        shutil.copy(f,work)
    imports=json.loads(run(laser,"test",work/"imports.lsrk","--json"))
    assert imports["ok"] and imports["passed"]==1
    lib=work/"libgd_native.rlib"
    run("rustc","--edition=2021","-O","-Cpanic=abort","--crate-type=rlib","--crate-name=gd_native",
        abi/"names.rs","-Lnative="+str(abi),"-lstatic=gd","-o",lib,cwd=rust)
    info=dict(native_imports=imports["passed"])
    for name in ["owner","probe"]:
        exe=work/name
        run("rustc",root/"oracle"/(name+".rs"),*flags,"--extern=gd_native="+str(lib),"-o",exe,cwd=rust)
        info[name]=int(run(exe).strip())
        assert info[name]>0
    exe=work/"stress"
    run("rustc",root/"oracle/stress.rs",*flags,"--extern=gd_native="+str(lib),"-o",exe,cwd=rust)
    count=int(run(exe).strip())
    assert count==23800
    details=dict(compiler=evidence["compiler"],rust=evidence["rust"],rustc=evidence["rustc"],host=evidence["host"],
                 source_sha256=evidence["rung1"]["source_sha256"],
                 commands=evidence["commands"][-2:],comparisons=count)
    Path("oracle/stress.json").write_text(json.dumps(details,indent=2)+"\n")
    print(count, "native comparisons passed",flush=True)
    return info

def targets(rows):
    wasm=work/"valid.wasm"
    run(laser,"build","names/identifier.lsrk","--target=wasm32","--lean","--release","-o",wasm)
    count=int(run("node","oracle/wasm.js",wasm).strip())
    assert count==sum(r.startswith("valid\t") for r in rows)
    src=work/"table.lsrk"
    tables=source()+Path("oracle/private.lsrk").read_text()+"\n".join(replay(rows))
    src.write_text(tables.replace("@export_abi\n","").replace("pub fn test_gd_","@export_abi\npub fn test_gd_"))
    proof=json.loads(run(laser,"verify",src,"--target=wasm32","--lean","--json"))
    assert proof["lean_certify_ok"]
    run(laser,"build",src,"--target=wasm32","--lean","--release","--wasm-ld-arg=-zstack-size=1048576","-o",work/"table.wasm")
    checked=int(run("node","oracle/table.js",work/"table.wasm"))
    assert checked==tables.count("pub fn test_gd_")
    arena=json.loads(run(laser,"test","oracle/arena-limit.lsrk","--json"))
    assert arena["ok"] and arena["passed"]==1
    return dict(wasm_identifiers=count,wasm_table_tests=checked,
                arena_limit_passed=arena["passed"],arena_limit_arms=arena["arms"])

def integration(abi):
    from integration import overlay
    dst=overlay(rust,abi,work)
    original=(rust/'layout/grid/src/named_lines.rs').read_text()
    names=Path('oracle/adapter/named_lines.rs').read_text()
    assert (dst/'layout/grid/src/named_lines.rs').read_text()==names+'\n'+original[original.index('#[cfg(test)]'):]
    info={"bypassed":["layout/grid/src/named_lines.rs"]}
    if (abi/'geo.rs').exists():
        info["bypassed"].append("layout/grid/src/style.rs")
        assert 'gd_item_bits' in (abi/'geo.rs').read_text()
        assert 'gd_geometry_call' in (abi/'geo.rs').read_text()
        full = Path('geometry/oracle/full/adapter')
        assert (dst/'layout/grid/src/geometry.rs').read_bytes()==(full/'geometry.rs').read_bytes()
        wire = (full/'wire.rs').read_text().replace('gd_native::gd_geometry_call','gd_native::geo::gd_geometry_call')
        assert (dst/'layout/grid/src/wire.rs').read_text()==wire
        assert 'mod wire;' in (dst/'layout/grid/src/lib.rs').read_text()
        info["bypassed"].append("layout/grid/src/geometry.rs")
        info["partial"]={}
    if (abi/'place.rs').exists():
        assert 'gd_repeat_plan_step' in (abi/'place.rs').read_text()
        info["bypassed"].append("layout/grid/src/repeat.rs")
        assert 'gd_item_range' in (abi/'place.rs').read_text() and (abi/'cells.rs').exists()
        info['bypassed'].append('layout/grid/src/placement.rs')
    for group in ('tracks','sizing'):
        if (abi/(group+'.rs')).exists():
            info['bypassed'].append('layout/grid/src/'+group+'.rs')
    if (abi/'sizing.rs').exists():
        # A live replacement can run on the integrated tests while the
        # owning group still has outstanding differential checks.
        import groups
        row,=[r for r in groups.coverage_rows() if r['rust_path']=='layout/grid/src/sizing.rs']
        if row['status']=='partial':
            info['partial'][row['rust_path']]=[row['notes']]
        # The arithmetic comparison describes these exact published bodies.
        tracks='\n'.join(Path('tracks/oracle',f).read_text() for f in ('format.rs','adapter/tracks.rs'))
        assert (dst/'layout/grid/src/tracks.rs').read_text()==tracks.replace(
            'use gd_tracks::{ffi as k, session::host::Session};',
            'use gd_native::{tracks::ffi as k, session::host::Session};')
        sizing=Path('sizing/oracle/adapter/sizing.rs').read_text()
        assert (dst/row['rust_path']).read_text()==sizing.replace(
            'use gd_sizing::host::Session;', 'use gd_native::sizing::host::Session;')
        assert 'coverage: &crate::placement::Placement,' in sizing and 'BTreeMap' not in sizing
        assert 'let mut s = session(true);' in sizing and 's.check_products(0, checked)' in sizing
        assert 'let (mut covered, mut value) = (1, 0);' in sizing
        assert '(covered, value) = (2, delta);' in sizing
        assert '.step(0, item_count as u64, &data, covered, value,' in sizing
        assert 'overflow(result[5]);' in sizing and 's.wrapping(0)' in sizing
        assert sizing.index('read_back(&mut s, tracks);') < sizing.index('overflow(kind.into());')
    if (abi/'lanes.rs').exists():
        assert (abi/'waterfall.rs').exists()
        info['bypassed'].append('layout/grid/src/lanes.rs')
    if (abi/'support.rs').exists():
        assert (abi/'holds.rs').exists()
        info['bypassed'].append('layout/grid/src/simple_inline/support.rs')
    if (abi/'updates.rs').exists():
        assert 'gd_update_step' in (abi/'updates.rs').read_text()
        assert (dst/'layout/grid/src/lanes/incremental.rs').read_bytes()==Path('lane_updates/oracle/adapter/incremental.rs').read_bytes()
        info['bypassed'].append('layout/grid/src/lanes/incremental.rs')
    if (abi/'patch.rs').exists():
        assert 'gd_patch_step' in (abi/'patch.rs').read_text()
        for name,helper in [('patch','inputs'),('patch_env','env_inputs')]:
            actual=dst/('layout/grid/src/simple_inline/'+name+'.rs')
            files=[Path('patch/oracle/adapter/'+name+'.rs'),Path('patch/oracle/'+helper+'.rs')]
            assert actual.read_text()=='\n'.join(p.read_text() for p in files)
            info['bypassed'].append('layout/grid/src/simple_inline/'+name+'.rs')
    if (abi/'position.rs').exists():
        from runpy import run_path
        assert (dst/'layout/grid/src/position.rs').read_text()==run_path('position/oracle/install.py')['source']()
        assert 'gd_position_offer' in (abi/'position.rs').read_text()
        info['bypassed'].append('layout/grid/src/position.rs')
    if (abi/'simple.rs').exists():
        expected=Path('simple/oracle/adapter/simple.rs').read_text().replace('guard.as_mut()?.ids[i].is_some()', 'guard.as_mut()?.has(i)')
        assert (dst/'layout/grid/src/simple_inline.rs').read_text()==expected
        assert 'gd_simple_step' in (abi/'simple.rs').read_text()
        info['bypassed'].append('layout/grid/src/simple_inline.rs')
    if (abi/'frame.rs').exists():
        from runpy import run_path
        assert (dst/'layout/grid/src/oof.rs').read_text()==run_path('frame/oracle/install.py')['oof']()
        assert 'gd_frame_flow' in (abi/'frame.rs').read_text()
        info['bypassed'].append('layout/grid/src/oof.rs')
        import seams
        assert (dst/'layout/grid/src/lib.rs').read_text()==seams.driver(run_path('frame/oracle/install.py')['driver']())
        for name in ('lib','lanes'):
            code=(dst/('layout/grid/src/'+name+'.rs')).read_text()
            assert 'fn(NodeKey) -> BoxChildren' not in code and 'GdChildWalk' in code
            assert 'crate::walk::Walk::start(self.children_of, ctx.node)' in code
        assert 'gd_child_walk(init[9])' in (dst/'layout/grid/src/lib.rs').read_text()
        assert 'gd_child_begin(plan,' in (dst/'layout/grid/src/walk.rs').read_text()
        assert 'fn r#coverage(' in (abi/'cells.rs').read_text()
        assert 'coverage.covered_line(axis, line)' in (dst/'layout/grid/src/sizing.rs').read_text()
        for file in ('lib','placement','sizing'):
            assert 'BTreeMap' not in (dst/('layout/grid/src/'+file+'.rs')).read_text()
        driver=(dst/'layout/grid/src/lib.rs').read_text()
        assert 'struct Distances(Vec<' not in driver and 'gd_frame_store' not in driver
        assert Path('oracle/adapter/distances.rs').read_text() in driver
        for op in ('lookup','insert'):
            assert 'fn r#'+op+'(' in (abi/'baselines.rs').read_text() and 's.'+op+'(0,' in driver
        assert 'gd_frame_baseline_key' in driver and 'gd_frame_record' in driver
        assert 'gd_frame_charge' in (abi/'frame.rs').read_text()
        for fn in ['gd_frame_transition','gd_frame_queue','gd_frame_slot','gd_frame_question','gd_frame_contribution']:
            assert fn in (abi/'frame.rs').read_text() and fn in (dst/'layout/grid/src/lib.rs').read_text(),fn
        info['bypassed'].append('layout/grid/src/lib.rs')
    for crate in ["exact-layout-grid","exact-layout-block"]:
        extra=["--","--include-ignored"] if crate=="exact-layout-grid" else []
        # Keep generated crate fingerprints specific to this adapter assembly.
        log=run("cargo","test","--offline","--locked","--target-dir",work/"integrated","-p",crate,*extra,cwd=dst)
        (work/(crate+".log")).write_text(log)
        cases=re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored",log)
        passed,failed,ignored=map(sum,zip(*(map(int,x) for x in cases)))
        assert passed and not failed
        if crate=="exact-layout-block":
            assert "named_grid_lines::editing_a_named_placement_matches_fresh_and_numeric_placement ... ok" in log
        else:
            assert not ignored and "repeated_lines::repeated_names_follow_the_count_before_collapse ... ok" in log
            if (abi/'lanes.rs').exists():
                cases=re.findall(r'#\[test\]\nfn (\w+)\(',(rust/'layout/grid/tests/grid_lanes.rs').read_text())
                assert len(cases)==8 and all('test '+name+' ... ok' in log for name in cases)
                info['lanes_cases']=cases
            if (abi/'patch.rs').exists():
                cases=re.findall(r'#\[test\]\nfn (\w+)\(',(rust/'layout/grid/tests/grid_solver/incremental_patch.rs').read_text())
                assert len(cases)==4 and all('test incremental_patch::'+name+' ... ok' in log for name in cases)
                info['patch_cases']=cases
            assert log.count("test repeated_lines::")==2
            assert log.count("test fractional_tracks::")==2
            assert log.count("test empty_baseline::")==3
        info[crate]=dict(passed=passed,failed=failed,ignored=ignored)
        print(crate,info[crate],flush=True)
    if (abi/'support.rs').exists():
        from runpy import run_path
        info['support_adapter_rows']=run_path('support/oracle/install.py')['compare_adapter'](run,dst,work)
        print('Native support adapter rows',info['support_adapter_rows'],flush=True)
    return info

def provider_checks():
    counts = {}
    for group in ('tracks', 'sizing'):
        counts[group] = {}
        for mode in ('replay', 'owner'):
            raw = run('python3', 'oracle/provider_check.py', group, mode)
            result = raw.splitlines()[-1]
            name, kind, count = result.split()
            assert (name, kind) == (group, mode) and int(count) > 0
            counts[group][mode] = int(count)
            print(result, flush=True)
    return counts

def main():
    evidence["base"]=base_snapshot.verify()
    if sys.argv[1:] == ["audit"]:
        import audit
        audit.validate(rust, source(), evidence["base"])
        return
    if sys.argv[1:] == ["sizing-bench"]:
        import groups
        stage=groups.group_directory(Path('sizing'),work)
        env=dict(os.environ,CARGO_TARGET_DIR=str(work/'cargo-sizing'))
        subprocess.run(['bash','./check.sh','bench'],cwd=stage,env=env,check=True)
        return
    if sys.argv[1:] == ["job-loans"]:
        import job_loans
        job_loans.verify(run, laser, work, evidence)
        return
    if sys.argv[1:] == ["name-controls"]:
        import name_controls
        name_controls.verify(run, rust, work, build(), harness(), evidence)
        return
    if sys.argv[1:] == ["arithmetic"]:
        import arithmetic
        arithmetic.compare(run, laser, rust, work, evidence)
        return
    if sys.argv[1:] == ["providers"]:
        provider_checks()
        return
    if sys.argv[1:] not in ([],["bench"],["joined-bench"],["profile"],["matrix"],["handoffs"],["build"],["stress"],["seams"]):
        raise SystemExit("Usage: ./check.sh [build|bench|sizing-bench|joined-bench|profile|matrix|handoffs|stress|providers|job-loans|name-controls|arithmetic|seams|audit]")
    if sys.argv[1:] == ["build"]:
        # Laser --owner calls rustc to validate bindings. Compile the owner
        # declarations inside the complete module and leave host glue to tests.
        import groups
        evidence["compiler"]=os.environ.get("GRID_COMPILER_COMMIT") or evidence["compiler"]
        evidence["build_targets"]=groups.build_targets(run,laser,work,groups.inventory(),source())
        (work/"build.json").write_text(json.dumps(evidence,indent=2)+"\n")
        print("Joined grid artifacts", work, flush=True)
        return
    if not sys.argv[1:]:
        import sweep
        sweep.verify()
    import seams
    abi=build()
    if sys.argv[1:] in ([], ["seams"]):
        import groups
        landed=groups.inventory(rust if not sys.argv[1:] else None)
        if not sys.argv[1:]:
            evidence["build_targets"]=groups.build_targets(run,laser,work,landed,source())
        evidence["schema"]=groups.imports(run,laser,work)
        evidence["joined"]=groups.joined(run,laser,work,landed,source())
        evidence["providers"]=groups.provider_libraries(run,laser,work,abi)
    if not sys.argv[1:]:
        import job_loans
        job_loans.verify(run, laser, work, evidence)
    flags=harness(sys.argv[1:]==["bench"])
    if sys.argv[1:] in (["joined-bench"],["profile"],["matrix"],["handoffs"],["seams"]):
        import groups
        from bench import joined_benchmark
        os.environ["GRID_STAGE"]=str(abi)
        if sys.argv[1:]!=["seams"]:
            groups.provider_libraries(run,laser,work,abi)
        for group in ("geometry","place","lanes","support","lane_updates","patch","position","simple","frame"):
            run("bash",group+"/check.sh","build")
        if sys.argv[1:]==["seams"]:
            evidence['shared']=seams.verify(run,laser,work,abi,rust,flags)
            evidence['rung3']=integration(abi)
            report=work/'seams.json'
            report.write_text(json.dumps(evidence,indent=2)+'\n')
            print('Combined seam evidence', report,flush=True)
            return
        seams.libraries(run,laser,work,abi)
        if sys.argv[1:]==["handoffs"]:
            import handoffs
            evidence['rung3']=integration(abi)
            return handoffs.additional_checks(run,rust,work,evidence)
        joined_benchmark(run,root,rust,abi,work,mode=sys.argv[1])
        return
    if sys.argv[1:]==["bench"]:
        from bench import benchmark
        benchmark(run,flags,root,rust,abi,work)
        return
    if sys.argv[1:]==["stress"]:
        print(native_checks(abi,flags))
        return
    os.environ["GRID_STAGE"]=str(abi)
    evidence["group_evidence"]={}
    import fixed
    cache=fixed.Cache(evidence, freeze=os.environ.get("GRID_FREEZE_FIXED") == "1")
    cache.require_runnable()
    evidence["groups"]=groups.checks(landed,work,evidence["group_evidence"],cache)
    assert (abi/"geo.rs").exists() and (abi/"place.rs").exists()
    evidence['shared']=seams.verify(run,laser,work,abi,rust,flags)
    evidence["provider_checks"]=provider_checks()
    rows,suite=harvest(flags)
    evidence["targets"]=targets(rows)
    evidence["native"]=native_checks(abi,flags)
    evidence["rung2"]=differentials(rows,suite)
    if "names" in cache.hits:
        evidence["rung2"]["rejected"]=cache.hits["names"]["fixed"]
        cache.check_replay("names",evidence)
    elif "names" in cache.fast:
        import seed_probe
        evidence["rung2"]["rejected"]=seed_probe.names(run,laser,work,source(),suite)
    else:
        evidence["rung2"]["rejected"]=mutations(suite)
    evidence["rung3"]=integration(abi)
    assert not any(evidence["groups"].values()),evidence["groups"]
    cache.finish(evidence)
    # The standalone geometry report belongs to its provider.
    shutil.copyfile(work/'cargo-geometry/geometry-results/evidence.json', 'oracle/geometry-run.json')
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

if __name__=="__main__":
    main()
