from pathlib import Path
import hashlib, json, os, platform, re, shlex, subprocess, sys

root = Path.cwd()
rust = Path(os.environ["RUST_TREE"]).resolve() if os.environ.get("RUST_TREE") else None
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "delivery-audit"
work.mkdir(parents=True,exist_ok=True)
laser = os.environ["LASER"]
entry = sys.argv[1:]
if entry[:1] in (["bench"],["k"]):
    work=work/("timings" if entry[0]=="bench" else "standalone")
    work.mkdir(exist_ok=True)
evidence = dict(host=platform.platform(), modules={}, setup=[], rung3={})
commands = evidence["setup"]
def verify_vendor():
    std=Path(os.environ["LASER_STD"]) if "LASER_STD" in os.environ else root.parents[2]/"std"
    ports=std.resolve().parent/"examples/exact3"
    versions=sorted(p for p in (ports/"base/snapshot").iterdir() if p.name.isdigit())
    copies={}
    for path in sorted(Path("vendor").rglob("*.lsrk")):
        data=path.read_bytes()
        if path.parts[1]=="base":
            matches=[p.name for p in versions if (p/path.name).is_file() and (p/path.name).read_bytes()==data]
            print(path,"matches snapshots",matches,flush=True)
            assert matches and matches[-1]==versions[-1].name, path
            copies[str(path)]=matches
        else:
            peer=ports/{"trust":"trust","crypto":"data/crypto"}[path.parts[1]]/path.name
            assert data==peer.read_bytes(),path
            copies[str(path)]=hashlib.sha256(data).hexdigest()
    return copies

evidence["vendor"]=verify_vendor()
profile = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "release"


def run(*args, cwd=root, mutant=False, env=None):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER")
    for path,key in [(root,"."),(profile.parent,"$CARGO_TARGET_DIR"),(rust,"$RUST_TREE")]:
        if path is None: continue
        cmd=cmd.replace(str(path),key)
    commands.append(cmd)
    p = subprocess.run(args, cwd=cwd, text=True, capture_output=True, env=env)
    if (p.returncode != 0) != mutant:
        raise RuntimeError(f"{cmd}\n{p.stdout}\n{p.stderr}")
    return p.stdout


def compile_rs(name, *link, env=None):
    run("rustc", "--edition=2021", "-Cpanic=abort", "-Copt-level=3",
        "-Ldependency=" + str(work / "deps"),
        "--extern", "exact_delivery=" + str(profile / "libexact_delivery.rlib"),
        *link, root / "oracle" / (name+".rs"), "-o", work / name, env=env, cwd=rust)


def native(src, name):
    # The C runtime header has the same basename for every module.
    abi=work/("abi_"+name)
    abi.mkdir(exist_ok=True)
    run(laser, "build", src, "--release", "--lean", "--emit-abi", abi,
        *(["--symbol-prefix","d"+name] if name in ("trust","evolution") else []),
        "--static-lib", work / ("lib" + name + ".a"))
    (work/(name+".rs")).write_bytes((abi/(name+".rs")).read_bytes())


def check_calls(name,text):
    # Both raw K and lowered Beam can otherwise compile an undefined
    # initializer as an operation with no effect. Scan the actual join,
    # including std definitions after lowering and all test helpers.
    code=re.sub(r'//[^\n]*|b?"(?:[^"\\]|\\.)*"',"",text)
    calls=set(re.findall(r"(?<!\.)\b(\w+)\s*\(",code))
    definitions=set(re.findall(r"\b(?:fn|record) (\w+)",code))
    builtins={"if","and","or","return","while","not","fixed_new","arena_new",
              "as_u8","as_u32","as_u64","as_i64","v128_all_ascii","v128_load_u","v128_or"}
    missing=calls-definitions-builtins
    assert not missing,(name,"undefined calls",sorted(missing))


def materialize(name,stem,text):
    if name in ("faults","evolution"): text=text.expandtabs(2)
    dependency=""
    if name in ("store","handoff"):
        # Imports must name siblings. Use a distinct directory per join so
        # concurrent workers never rewrite a module under another build.
        # Keep imports first, then the wire helpers before their callers.
        declaration='from "blob_rows.lsrk" import DelBlob\n'
        assert text.count(declaration)==1
        text=declaration+text.replace(declaration,"")
        path=work/(stem+".lsrk")
        dest=path.parent/("rows_"+name)
        dest.mkdir(exist_ok=True)
        dependency=Path("blob_rows.lsrk").read_text()
        (dest/"blob_rows.lsrk").write_text(dependency)
        stem=str(dest/path.stem)
    names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",text,re.M)
    assert len(names)==len(set(names)), [n for n in names if names.count(n)>1]
    src = work / (stem+".lsrk")
    src.write_text(text)
    if name in ("transfer","trust"):
        beam = run(laser,"lower-k",src)
        src=src.with_suffix(".lsr")
        std=Path(os.environ["LASER_STD"]) if "LASER_STD" in os.environ else root.parents[2]/"std"
        src.write_text((std/"sha256.lsr").read_text()+"\n"+((std/"utf8.lsr").read_text() if name=="trust" else "")+"\n"+beam)
    check_calls(name,dependency+"\n"+src.read_text())
    return src


def suite_tests(name,vectors):
    checks = vectors.splitlines()
    tests = "".join(f"\n@export_abi\npub fn test_del_{name}_{i}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n"
                    for i, expr in enumerate(checks))
    helpers = root / "oracle" / (name+".lsrk")
    if helpers.exists():
        tests = "\n"+helpers.read_text()+tests
    if name in ("transfer","trust"):
        tests="\n"+Path("oracle/sha.lsrk").read_text()+tests
    return tests


def test_report(src,mutant=False):
    report=json.loads(run(laser,"test",src,"--json",mutant=mutant))
    assert report["test_report_version"]==2 and report["entry_errors"]==0,report
    item,=report["entries"]
    assert item["status"]=="complete" and Path(item["path"]).resolve()==src.resolve(),item
    assert item["tests"] and all(t["status"] in ("passed","failed") for t in item["tests"])
    assert report["ok"] == (not mutant) and bool(report["failed"])==mutant
    return report


def check(name, sources):
    global commands
    report = {"rung1": {"commands": []}, "rung2": {"commands": [], "rejected": []}}
    evidence["modules"][name] = report
    print(name, flush=True)
    commands = report["rung1"]["commands"]
    raw = "\n".join(Path(x+".lsrk").read_text() for x in sources)
    def source(stem,text): return materialize(name,stem,text)
    if name in ("store","handoff"):
        report["rung1"]["imports"]={"blob_rows.lsrk":hashlib.sha256(Path("blob_rows.lsrk").read_bytes()).hexdigest()}
    src = source(name,raw)
    proof = json.loads(run(laser, "verify", src, "--lean", "--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    approved = proof["lean_approved_sites"]
    report["rung1"].update(approved=approved, residual=proof["lean_total_sites"]-approved,
                           sha256=hashlib.sha256(raw.encode()).hexdigest())
    native(src, name)
    diff = report["rung2"]
    commands = diff["commands"]
    vectors = run(work / "vectors", name, cwd=rust)
    recorded = root/"oracle"/(name+".vectors")
    (work / (name+".vectors")).write_text(vectors)
    if vectors!=recorded.read_text():
        import difflib
        raise AssertionError("".join(difflib.unified_diff(recorded.read_text().splitlines(True),vectors.splitlines(True),fromfile=str(recorded),tofile="regenerated"))[:2000])
    checks = vectors.splitlines()
    tests = suite_tests(name,vectors)
    suite = source(name+"_suite",raw+tests)
    verdict = test_report(suite)
    assert verdict["ok"] and verdict["passed"] == tests.count("pub fn test_del_") + {"trust":2,"transfer":1}.get(name,0) and checks
    assert set(verdict["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    diff.update(vectors=len(checks),tests=verdict["passed"], arms=verdict["arms"],
                vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest())
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        module, old, new = line.split("\t")
        if module != name:
            continue
        assert old in raw or (name=="trust" and old in tests), old
        mutated = source(name+"_mutant",(raw+tests).replace(old,new,1))
        answer = test_report(mutated,mutant=True)
        assert answer["failed"]
        diff["rejected"].append([old,new,answer["failed"]])
    assert diff["rejected"]
    wasm = work / (name+".wasm")
    run(laser, "build", suite, "--target=wasm32", "--release", "--lean", "-o", wasm)
    diff["wasm32"] = int(run("node", "oracle/wasm.js", wasm))
    assert diff["wasm32"] == tests.count("pub fn test_del_")
    print("Lean", approved, "residual", report["rung1"]["residual"],
          "vectors", len(checks), "mutants", len(diff["rejected"]), flush=True)


modules = {"faults": ["vendor/base/007/text","wire","faults"], "evolution":["vendor/base/007/text","tables/debug_ranges","wire","evolution"], "transfer":["vendor/crypto/sha256","vendor/trust/lib","transfer"], "record":["record"],"store":["wire","store"], "boot":["boot"], "collection":["directory","collection"],
    "handoff":["wire","handoff"],"lifecycle":["lifecycle"],"startup":["startup"],"files":["files"],"boot_bytes":["wire","boot_bytes"],"manifest":["wire","manifest"],"assets":["assets"],"host":["wire","host"],"trust":["vendor/crypto/sha256","vendor/trust/lib","vendor/trust/origin","vendor/trust/parse","vendor/trust/serialize","vendor/crypto/sha512","vendor/trust/field","vendor/trust/ed25519","vendor/trust/threshold","vendor/trust/epoch","vendor/trust/release","vendor/trust/verify"],
    "signature":["vendor/crypto/sha512","vendor/trust/field","vendor/trust/ed25519"]}
if entry[:1] in (["replay"],["sample"],["k"]):
    # This path deliberately needs neither an Exact3 checkout nor Cargo.
    import tempfile
    for name in entry[1:] or modules:
        raw="\n".join(Path(x+".lsrk").read_text() for x in modules[name])
        vectors=Path("oracle",name+".vectors").read_text()
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            if entry[0]=="k":
                native(materialize(name,name,raw),name)
            src=materialize(name,str(Path(tmp)/(name+"_suite")),raw+suite_tests(name,vectors))
            if entry[0]=="k":
                wasm=Path(tmp)/"standalone.wasm"
                run(laser,"build",src,"--target=wasm32","--release","--lean","-o",wasm)
                count=int(run("node","oracle/wasm.js",wasm))
                assert count==suite_tests(name,vectors).count("pub fn test_del_") and count>0
            if entry[0]=="sample":
                wasm=Path(tmp)/"challenge.wasm"
                run(laser,"build",src,"--target=wasm32","--dev","--lean","-o",wasm)
                count=int(run("node","oracle/wasm.js",wasm))
                assert count==suite_tests(name,vectors).count("pub fn test_del_") and count>0
                print(name,count)
                continue
            result=test_report(src)
            assert result["ok"] and result["passed"]>=len(vectors.splitlines())>0
            print(name,result["passed"])
    sys.exit(0)

assert rust and (rust/"delivery/src/lib.rs").exists(), "Set RUST_TREE to the Exact3 checkout"
def compiler_pin():
    return os.environ.get("LASER_PIN") or os.environ["K_PIN"]

evidence.update(compiler_pin=compiler_pin(),rust_pin=os.environ.get("EXACT3_PIN") or
                run("git","rev-parse","HEAD",cwd=rust).strip(),rustc=run("rustc","--version",cwd=rust).strip())
assert evidence["rustc"].startswith("rustc 1.100.1 ")
artifacts = run("cargo", "build", "--release", "--offline", "--locked",
                "--message-format=json", "-p", "exact-delivery", cwd=rust)
deps = work / "deps"
deps.mkdir(exist_ok=True)
for old in deps.iterdir():
    old.unlink()
for msg in map(json.loads, artifacts.splitlines()):
    for path in msg.get("filenames", []):
        if path.endswith((".rlib", ".so", ".dylib")):
            (deps / Path(path).name).symlink_to(path)
if entry == ["bench"]:
    sys.path.insert(0,str(root / "oracle/adapter"))
    from paired import pairs,measure
    for name,parts in modules.items():
        raw="\n".join(Path(x+".lsrk").read_text() for x in parts)
        native(materialize(name,name,raw),name)
    compile_rs("bench", "-Lnative="+str(work), "-lstatic=faults",
               env=dict(os.environ,BINDINGS=str(work / "faults.rs")))
    _,rss,output=measure([work/"bench"],work)
    print(output.decode(),end="")
    print("Combined peak RSS (KiB)",rss,flush=True)
    pairs(run,work,rust,modules)
else:
    run("rustc","--edition=2021","-O",root/"oracle/debug_ranges.rs","-o",work/"debug_ranges",cwd=rust)
    table=run(work/"debug_ranges")
    assert table==Path("tables/debug_ranges.lsrk").read_text()
    evidence["debug_ranges_sha256"]=hashlib.sha256(table.encode()).hexdigest()
    from max_boot import extract_boot
    extract_boot(rust,work)
    faults=(rust/"delivery/tests/faults.rs").read_text()
    calls="".join(name+"();" for name in re.findall(r"#\[test\]\s+fn (\w+)",faults))
    faults=faults.replace("#[test]","").replace("symbolicate(&","super::capture(&")
    faults=faults.replace("fn archive()","pub fn archive()").replace("fn identity(","pub fn identity(")
    (work/"fault_cases.rs").write_text(faults+"\npub fn run_all(){"+calls+"}\n")
    cases = (rust / "delivery/tests/evolution.rs").read_text()
    names = re.findall(r"#\[test\]\s+fn (\w+)",cases)
    calls = "".join(name+"();" for name in names)
    cases = cases.replace("#[test]", "").replace("check_beta_ota_evolution(", "super::beta(").replace("check_ga_ota_evolution(", "super::ga(").replace("SafeModeRefusal::check_embedded(", "super::safe(")
    (work / "evo.rs").write_text(cases+"\npub fn run_all(){"+calls+"}\n")
    libs=[arg for lib in ("exact_trust","ring","tempfile","rustix","serde","serde_json") for arg in
          ("--extern",lib+"="+str(next(deps.glob("lib"+lib+"-*.rlib"))))]
    directory=(rust/"delivery/src/directory.rs").read_text()
    guard=re.search(r'if (entry\.file_name\(\) != c"\." .*?) \{',directory).group(1)
    directory+='\npub fn accepts(name:&std::ffi::CStr)->bool { '+guard.replace("entry.file_name()","name")+' }\n'
    (work/"directory_probe.rs").write_text(directory)
    if sys.platform=="darwin":
        evidence["not_run"]=["non-UTF8 directory entry disk round-trip (APFS)"]
    collection=(rust/"delivery/src/collection.rs").read_text()
    start=collection.index("fn digest_name(")
    (work/"digest_name.rs").write_text(collection[start:collection.index("\n}",start)+2])
    # Use the pinned private serde implementations for all three records.
    rec=(rust/"delivery/src/record.rs").read_text()
    types=work/"store_types.rs"
    types.write_text(
        rec[rec.rindex("#[derive",0,rec.index("pub(crate) struct Stage {")):
            rec.index("\n}",rec.index("pub(crate) struct TrustCheckpoint {"))+2]+"\n")
    compile_rs("vectors",*libs,env=dict(os.environ,STORE_TYPES=str(types),DIGEST_NAME=str(work/"digest_name.rs"),DIRECTORY=str(work/"directory_probe.rs"),MAX_BOOT=str(work/"max_boot.rs"),FAULT_CASES=str(work/"fault_cases.rs"),EVOLUTION_CASES=str(work / "evo.rs"),
                                       COMMON=str(rust / "delivery/tests/common/mod.rs")))
    # Only a full check creates proof data. Retain the completed module
    # run for diagnosing a failure in the later native integration.
    stage=work/"modules.json"
    def fingerprint():
        digest=hashlib.sha256()
        for path in sorted([*root.rglob("*.lsrk"), *Path("oracle").glob("*.rs"),
                            *Path("oracle").glob("*.vectors"),Path("oracle/check.py"),
                            Path("oracle/mutations.tsv"), Path("oracle/max_boot.py"),
                            *work.glob("lib*.a"), *(work/(m+".rs") for m in modules)]):
            digest.update(path.read_bytes())
        return digest.hexdigest()
    if not entry:
        import multiprocessing
        def verify_module(name):
            check(name,modules[name])
            return name,evidence["modules"][name]
        with multiprocessing.get_context("fork").Pool(2) as pool:
            checked=dict(pool.imap_unordered(verify_module, sorted(modules,key=lambda m:m!="trust")))
        evidence["modules"]={name:checked[name] for name in modules}
        from mutation_inputs import verify
        evidence["historical_samples"]=verify(modules,suite_tests)
        stage.write_text(json.dumps(dict(fingerprint=fingerprint(), evidence=evidence)))
    elif entry==["resume"]:
        saved=json.loads(stage.read_text())
        assert saved["fingerprint"]==fingerprint()
        for k in ("compiler_pin","rust_pin","rustc","host"):
            assert evidence[k]==saved["evidence"][k]
        evidence=saved["evidence"]
        from mutation_inputs import verify
        assert evidence["historical_samples"]==verify(modules,suite_tests)
        entry=[]
    elif entry!=["integrate"]:
        for name in entry:
            check(name,modules[name])
    if not entry or entry==["integrate"]:
        sys.path.insert(0,str(root / "oracle/adapter"))
        from integrate import tests, build_journeys
        commands=evidence["rung3"]["commands"]=[]
        evidence["rung3"].update(tests(run,work,rust,modules))
        build_journeys(run,work,rust)
        print("hybrid tests",evidence["rung3"]["passed"],flush=True)
        if not entry:
            assert fingerprint()==json.loads(stage.read_text())["fingerprint"]
        if not entry and sys.platform=="linux":
            output=run("python3","-B","oracle/traces.py")
            evidence["rung3"]["journey"]=json.loads(output.splitlines()[-1])
            print("traces",evidence["rung3"]["journey"],flush=True)
        elif not entry:
            evidence["rung3"]["journey"]={"not_run":"Linux strace injection"}
    assert evidence["compiler_pin"] == compiler_pin()
    if not entry:
        assert fingerprint()==json.loads(stage.read_text())["fingerprint"]
        (work/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
        print("Evidence",work/"evidence.json")
