"""Use Cargo's actual release artifacts at the pin, including its transitive dependencies."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess as sp
import sys
import tempfile

import windows
from audit import audit, joined, helper_source
s = Path(os.environ["TMPDIR"]).resolve()
# Keep scratch paths consistent with the physical paths returned for open files.
os.environ["TMPDIR"] = str(s)
rust = Path(os.environ.get("RUST_TREE",".")).resolve()
laser = os.environ["LASER"]
os.environ["CARGO_MANIFEST_DIR"] = str(rust / "fs")
os.environ["K_BINDINGS"] = str(s / "efs.rs")
report = {"host": platform.platform(), "entry": "./check.sh",
          "rust_pin": os.environ["EXACT3_PIN"],
          "compiler_pin": os.environ.get("LASER_PIN") or os.environ["K_PIN"],
          "compiler_command": 'git -C "$(dirname "$(realpath "$LASER")")" rev-parse HEAD'}
compiler_head = sp.check_output(["git", "-C", Path(laser).resolve().parent,
                                 "rev-parse", "HEAD"], text=True).strip()
assert report["compiler_pin"] == compiler_head, "compiler checkout and advertised pin differ"
steps = {key: {"commands": []} for key in ["baseline", "rung1", "rung2", "wasm", "integration"]}
report.update(steps)
phase = steps["baseline"]


def run(*args, reject=False, **kw):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER")
    for root,token in [(s,"$TMPDIR"),(Path.cwd(),"."),(rust,"$RUST_TREE"),(Path(os.environ["CARGO_TARGET_DIR"]),"$CARGO_TARGET_DIR")]:
        cmd=cmd.replace(str(root),token)
    if "RUST_SYSROOT" in report:
        cmd=cmd.replace(report["RUST_SYSROOT"],"$RUST_SYSROOT")
    cmd = cmd.replace(str(Path(os.environ["CARGO_TARGET_DIR"]).resolve()), "$CARGO_TARGET_DIR")
    phase["commands"].append(cmd)
    p = sp.run(args, text=True, capture_output=True, **kw)
    if bool(p.returncode) != reject or (reject and "--json" in args and not p.stdout.startswith("{")):
        raise RuntimeError(cmd+"\n"+p.stderr+"\n"+p.stdout[-4000:])
    if len(args)>1 and args[0]==laser and args[1]=="test":
        data=json.loads(p.stdout)
        entries=data["entries"]
        assert data["test_report_version"]==2 and len(entries)==1
        assert entries[0]["path"]==str(args[2]) and entries[0]["status"]=="complete", entries[0]
        assert data["ok"]!=reject and not data["entry_errors"]
    return p.stdout


def compile_rs(src, name, *args, deps=("exact_fs", "exact_grants", "tempfile")):
    extern = [v for lib in deps for v in ("--extern", lib+"="+libs[lib])]
    run("rustc", "--edition=2021", "-O", Path(src).resolve(), "-Ldependency="+str(s/"deps"),
        *extern, *args, "-o", s/name, cwd=rust)


def native():
    run(laser, "build", s/"efs.lsrk", "--lean", "--release", "--emit-abi", s,
        "--static-lib", s/"libefs.a")


def harvest():
    observer = s/"libobserver.rlib"
    compile_rs("oracle/harvest.rs",observer,"--crate-type=rlib","--crate-name","observer")
    compile_rs(rust/"fs/tests/seeded.rs","observed","--test","--extern","exact_fs="+str(observer),
               deps=("exact_grants","tempfile"))
    records = s/"seeded.txt"
    records.unlink(missing_ok=True)
    stats = run(s/"observed","--test-threads=1",env=dict(os.environ,EFS_RECORD=str(records)))
    assert passed(stats)==steps["baseline"]["tests"]
    lines = records.read_text().splitlines()
    phase["observed_calls"] = len(lines)
    return "".join(f"pub fn test_efs_seed_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_seeded_case({line})\n"
                   for i,line in enumerate(lines))


def private_vectors():
    # Keep every line of the inactive implementation, including its body.
    src = (rust/"fs/src/app_fs.rs").read_text()
    start = src.index("mod implementation {")
    end = src.index("\n}",start)+2
    modules = s/"modules.rs"
    modules.write_text(f'#[path="{rust}/fs/src/lib.rs"] mod reference;\nuse reference::*;\n'+src[start:end])
    os.environ["EFS_MODULES"] = str(modules)
    compile_rs("oracle/private.rs","private_stock",deps=("exact_grants","tempfile","libc","sha2","getrandom","serde_json"))
    cases = run(s/"private_stock")
    Path("oracle/private.txt").write_text(cases)
    phase["private_module_vectors"] = cases.count("pub fn test_efs_")
    return cases


def passed(stdout):
    return sorted(re.findall(r"^test ([\w:]+) \.\.\. ok$",stdout,re.M))


def bypass():
    # Build another adapter with every K binding returning early. Do not
    # link the library, so a call which escapes substitution fails to link.
    real=Path(os.environ["K_BINDINGS"])
    src=real.read_text()
    code,count=re.subn(r"(?ms)^(pub fn efs_\w+\([^\n]*?\) -> Result<[^\n]+? \{).*?^\}",
                       r"\1 Ok(Default::default()) }",src)
    assert count==src.count("pub fn efs_")>0
    fake=s/"bypass.rs"
    fake.write_text(code)
    bridge=s/"libbypass.rlib"
    os.environ["K_BINDINGS"]=str(fake)
    try:
        compile_rs("oracle/adapter/lib.rs",bridge,"--crate-type=rlib","--crate-name","bypass",
                   "-Aunused_variables",deps=("exact_grants","libc","getrandom"))
    finally:
        os.environ["K_BINDINGS"]=str(real)
    compile_rs(rust/"fs/tests/seeded.rs","skipped","--test","--extern","exact_fs="+str(bridge),
               deps=("exact_grants","tempfile"))
    case="seeded_two_sessions_have_isolated_fs_roots"
    failure=run(s/"skipped","--exact",case,reject=True,timeout=30)
    assert f"test {case} ... FAILED" in failure, failure
    win=(rust/"fs/src/windows_path.rs").read_text()
    unit=s/"windows_tests.rs"
    unit.write_text(win[win.index("#[cfg(test)]"):win.index("#[derive(Clone, Debug)]")])
    os.environ["WIN_CASES"]=str(unit)
    os.environ["K_BINDINGS"]=str(fake)
    try:
        compile_rs("oracle/adapter/windows.rs","win_skipped","--test","-Aunused_variables",deps=())
    finally:
        os.environ["K_BINDINGS"]=str(real)
    windows=run(s/"win_skipped",reject=True)
    failed=re.findall(r"^test ([\w:]+) \.\.\. FAILED$",windows,re.M)
    assert len(failed)==unit.read_text().count("#[test]")>0
    phase["bypass"]={"entries":count,"failed_test":case,"windows_failed":sorted(failed)}
    print("Bypass rejected",count,case,flush=True)


def check_names(label, actual, expected):
    if actual != expected:
        raise AssertionError(f"{label}: missing {sorted(expected-actual)}, unexpected {sorted(actual-expected)}")


def binding_contract():
    # Keep both sides independent of the adapter being tested. A deleted
    # call must be visible even when the replacement returns the right value.
    def pinned(name):
        names = Path("oracle",name).read_text().splitlines()
        assert names and names==sorted(set(names)), name
        return set(names)
    required = pinned("adapter-bindings")
    internal = pinned("k-only-bindings")
    assert required.isdisjoint(internal)
    calls = {name for path in Path("oracle/adapter").glob("*.rs")
             for name in re.findall(r"\b(efs_\w+)\(",path.read_text())}
    check_names("adapter call sites", calls, required)
    return required, internal


def individual(real):
    # Replay only the first call of one chosen binding as a failed FFI
    # completion. Later calls, including cleanup in Drop, run normally.
    # No test-only branches in the adapter itself.
    pattern = r"(?m)^pub fn (efs_\w+)\(.*\) -> Result<.*> \{"
    wrong = {
        "efs_quote_size": ("return Ok(s.len() as u64 + 2);", ["extra"]),
        "efs_timeout": ("return Ok(0);", ["extra"]),
        "efs_stat_size": ("return Ok(64);", ["extra"]),
        "efs_finish": ("return Ok(0);", ["extra"]),
        "efs_guard_check": ("return Ok(true);", ["vectors","extra"]),
        "efs_copy": ("return Ok(0);", ["extra"]),
        "efs_admit_operation": ("return Ok(true);", ["vectors"]),
        "efs_publish_source": ("span[..3].copy_from_slice(&[0,0,path.len() as u32]); return Ok(0);", ["extra"]),
    }
    def fault(match):
        inject = ""
        if match[1] in wrong:
            inject = """
    if std::env::var("EFS_WRONG").as_deref() == Ok("%s") {
        eprintln!("WRONG %s");
        %s
    }
""" % (match[1],match[1],wrong[match[1]][0])
        name=match[1]
        # Verify a real FFI call even if a substitute supplies a previously
        # observed successful scalar. Check before any output loan is consumed.
        body=match[2]
        call=r"(?m)^(    let st = unsafe \{ laser_"+name+r"\(.*\) \};)$"
        body,count=re.subn(call, r"\1\n    crossed = true;", body)
        assert count==1,name
        return match[0][:match.start(2)-match.start()] + """
    static SEEN: std::sync::Once = std::sync::Once::new();
    let mut efs_probe_first = false;
    SEEN.call_once(|| { efs_probe_first = true; });
    if efs_probe_first {
        eprintln!("CALL %s");
        if std::env::var("EFS_SKIP").as_deref()==Ok("%s") {
            return Err(LaserError::Fail(58193));
        }
    }
""" % (name,name) + inject + """
    let mut crossed = false;
    let value = (|| {
        if efs_probe_first && std::env::var("EFS_REPLAY").as_deref()==Ok("%s") {
            return Ok(std::env::var("EFS_VALUE").unwrap().parse().unwrap());
        }
%s
    })();
    assert!(crossed, "missing K call %s");
    if efs_probe_first {
        if let Ok(v)=value { eprintln!("ANSWER %s {}",v); }
    }
    value
}""" % (name,body,name,name)

    src = real.read_text()
    instrumented = s/"instrumented.rs"
    instrumented.write_text(re.sub(pattern+r"([\s\S]*?)^\}", fault, src))
    os.environ["K_BINDINGS"] = str(instrumented)
    bridge = s/"libfault.rlib"
    link = ("-Lnative="+str(s), "-lstatic=efs")
    suites = {}
    try:
        compile_rs("oracle/adapter/lib.rs", bridge, "--crate-type=rlib", "--crate-name", "fault",
                   deps=("exact_grants","libc","getrandom"))
        compile_rs("oracle/adapter/windows.rs", "fault_win", "--test", *link, deps=())
        suites["win"] = (["--nocapture"], None)
        for tag, path, args, expected in [
            ("seeded", rust/"fs/tests/seeded.rs", ["--test"], None),
            ("vectors", "oracle/vectors.rs", ["--cfg", "adapter"], (s/"adapter.txt").read_text()),
            ("extra", "oracle/extra.rs", [], (s/"extra.rust").read_text()),
            ("private", "oracle/private.rs", ["--cfg", "adapter"],
             Path("oracle/private.txt").read_text().split("pub fn test_efs_create_0",1)[1])]:
            deps = ("exact_grants","tempfile") + (("serde_json",) if tag=="vectors" else ())
            compile_rs(path,"fault_"+tag,*args,"--extern","exact_fs="+str(bridge),*link,deps=deps)
            if tag=="private":
                expected = "pub fn test_efs_create_0"+expected
            suites[tag] = (["--nocapture"] if expected is None else [], expected)
    finally:
        os.environ["K_BINDINGS"] = str(real)
    refused = {}
    phase["wrong_answers"] = {}
    phase["replayed_binding_bypass"] = {}
    for tag, (args, expected) in suites.items():
        cmd = [s/("fault_"+tag), *args]
        def replay(skip, value="", cached="", answer=""):
            phase["commands"].append("EFS_REPLAY="+cached+" EFS_VALUE="+answer+" EFS_SKIP="+skip+" EFS_WRONG="+value+" "+shlex.join(["$TMPDIR/"+cmd[0].name,*args]))
            with tempfile.TemporaryDirectory(dir=s) as folder:
                (Path(folder)/"src").mkdir()
                return sp.run(cmd, text=True, capture_output=True, timeout=60,
                              env=dict(os.environ, EFS_REPLAY=cached, EFS_VALUE=answer, EFS_SKIP=skip, EFS_WRONG=value, FIXTURE_ROOT=folder))
        baseline = replay("")
        assert baseline.returncode==0, baseline.stderr
        if expected is not None:
            assert baseline.stdout==expected, tag
        reached = set(re.findall(r"^CALL (efs_\w+)$", baseline.stderr, re.M))
        answers=dict(re.findall(r"^ANSWER (efs_\w+) (\w+)$",baseline.stderr,re.M))
        assert reached and reached==answers.keys(), (tag,reached-answers.keys())
        for name, (_, programs) in wrong.items():
            if tag not in programs:
                continue
            assert name in reached and expected is not None, (tag,name)
            result = replay("", name)
            assert "WRONG "+name in result.stderr, (tag,name)
            assert result.returncode or result.stdout!=expected, (tag,name,"wrong answer survived")
            probes={"efs_guard_check":"guard desktop ", "efs_copy":"copy identity ",
                    "efs_quote_size":"charge text ", "efs_timeout":"charge timeout ",
                    "efs_stat_size":"charge stat ", "efs_finish":"charge text "}
            if tag=="extra" and name in probes:
                prefix = probes[name]
                def observations(text):
                    return [line for line in text.splitlines() if line.startswith(prefix)]
                assert result.returncode==0 and observations(result.stdout)
                assert observations(result.stdout)!=observations(expected)
            phase["wrong_answers"].setdefault(name,{})[tag] = "test failure" if result.returncode else "output mismatch"
        for name in sorted(reached - refused.keys()):
            result = replay(name)
            assert result.returncode and "Fail(58193)" in result.stderr, (name,tag,result.stderr[-700:])
            refused[name] = tag
            cached=replay("",cached=name,answer=answers[name])
            assert cached.returncode and "missing K call "+name in cached.stderr, (name,tag,cached.stderr[-700:])
            phase["replayed_binding_bypass"][name]=tag
    required, internal = binding_contract()
    check_names("traced bindings", refused.keys(), required)
    check_names("replayed bindings", phase["replayed_binding_bypass"].keys(), required)
    unused = set(re.findall(pattern,src))-refused.keys()
    check_names("bindings without direct callers", unused, internal)
    phase["native_entry_bypass"] = refused
    phase["bypass"]["no_direct_adapter_call"] = sorted(unused)
    phase["bypass"]["required_direct"] = sorted(required)
    print("Individually refused native binding errors",len(refused),flush=True)


def generated():
    # Keep the private Unix path parser and argument conversion verbatim.
    src=(rust/"fs/src/app_fs_unix.rs").read_text()
    parser=src[src.index("    pub(super) fn parse<'a>"):src.index("    pub(crate) fn open_parent")]
    src=(rust/"fs/src/fs_more.rs").read_text()
    arg=src[src.index("fn argument("):src.index("fn failed(")]
    module=s/"parse.rs"
    module.write_text("mod stock { use exact_fs::FsError; pub struct App; impl App {\n"
                      +parser+"}\npub(super) "+arg+"}\n")
    os.environ["FS_PARSE_MODULE"]=str(module)
    win_module=s/"reference.rs"
    win_module.write_text(f'#[path="{rust}/fs/src/windows_path.rs"] mod reference;\n')
    os.environ["FS_WINDOWS_MODULE"]=str(win_module)
    compile_rs("oracle/generated.rs","generated","-Lnative="+str(s),"-lstatic=efs",
               deps=("exact_fs","tempfile","serde_json"))
    result=run(s/"generated").strip()
    print(result,flush=True)
    seed,count=map(int,result.splitlines()[-1].split()[1::2])
    phase["growth"]= [dict(zip(("entries","insert_ns","take_ns","drain_ns","guard_ns","height"),map(int,row.split()[1:]))) for row in result.splitlines() if row.startswith("growth ")]
    phase["descending_heights"] = [dict(zip(("entries","height"),map(int,row.split()[1:])))
                                   for row in result.splitlines() if row.startswith("descending ")]
    assert phase["growth"] and len(phase["descending_heights"])==len(phase["growth"])
    assert count>=1_000_000
    phase["generated"]={"seed":seed,"cases_per_entry":count}


def integrate():
    # Keep Rust value layouts and names, excluding all reference functions.
    specs = {"lib":"FsError", "fs":"ResultLimits FsOp FsResult Stat FsContext",
             "documents":"DocumentAccess DocumentErrorKind DocumentError",
             "fs_roots":"KnownFolder FsRoots"}
    declarations = []
    for module, types in specs.items():
        src = (rust/"fs/src"/(module+".rs")).read_text()
        for name in types.split():
            header = r"(?m)^(?:#\[derive\([^\n]*\)\]\n)?pub (?:struct|enum) "+name+r"\b.*?\n\}"
            found = re.search(header, src, re.S)[0]
            assert "fn " not in found
            declarations.append(found)
    assert "\n".join(declarations).strip()==Path("oracle/adapter/types.rs").read_text().strip()
    bridge = s/"libadapter.rlib"
    compile_rs("oracle/adapter/lib.rs",bridge,"--crate-type=rlib","--crate-name","efs_adapter",
               deps=("exact_grants","libc","getrandom"))
    compile_rs(rust/"fs/tests/seeded.rs","integrated","--test","--extern","exact_fs="+str(bridge),
               "-Lnative="+str(s),"-lstatic=efs",deps=("exact_grants","tempfile"))
    result = run(s/"integrated")
    print(result,flush=True)
    phase["tests"] = sorted(re.findall(r"^test ([\w:]+) \.\.\. ok$",result,re.M))
    assert phase["tests"] == steps["baseline"]["tests"]
    phase["rust_source_checks"] = phase["tests"].count("windows_fs_sources_keep_cross_platform_contract")
    phase["functional"] = len(phase["tests"]) - phase["rust_source_checks"]
    phase["dependent"] = None
    compile_rs("oracle/vectors.rs","adapter_vectors","--cfg","adapter","--extern","exact_fs="+str(bridge),
               "-Lnative="+str(s),"-lstatic=efs",deps=("exact_grants","tempfile","serde_json"))
    with tempfile.TemporaryDirectory(dir=s) as folder:
        root=Path(folder)
        (root/"src").mkdir()
        other = run(s/"adapter_vectors",env=dict(os.environ,FIXTURE_ROOT=folder))
        files = [p for p in root.rglob("*") if p.is_file()]
        contract=(rust/"fs/tests/seeded.rs").read_text().split("fn windows_fs_sources_keep_cross_platform_contract()")[1]
        fixtures=re.findall(r'"(src/[^"]+|Cargo.toml)"',contract)
        assert fixtures and {str(path.relative_to(root)) for path in files} == set(fixtures)
        assert other.count("pub fn test_efs_fixture_") == len(fixtures)
        for path in files:
            assert path.read_bytes()==(rust/"fs"/path.relative_to(root)).read_bytes()
        os.environ["CARGO_MANIFEST_DIR"]=folder
        try:
            compile_rs(rust/"fs/tests/seeded.rs","source_contract","--test","--extern","exact_fs="+str(bridge),
                       "-Lnative="+str(s),"-lstatic=efs",deps=("exact_grants","tempfile"))
            result=run(s/"source_contract","--exact","windows_fs_sources_keep_cross_platform_contract")
            assert passed(result)==["windows_fs_sources_keep_cross_platform_contract"]
        finally:
            os.environ["CARGO_MANIFEST_DIR"]=str(rust/"fs")
        phase["source_contract_replay"]={"files":len(files),"reads":other.count("pub fn test_efs_fixture_"),"passed":len(passed(result))}
    (s/"adapter.txt").write_text(other)
    assert other == Path("oracle/vectors.txt").read_text()+Path("oracle/operations.txt").read_text(), "mismatched adapter transcript"
    win=(rust/"fs/src/windows_path.rs").read_text()
    unit=s/"windows_tests.rs"
    unit.write_text(win[win.index("#[cfg(test)]"):win.index("#[derive(Clone, Debug)]")])
    os.environ["WIN_CASES"]=str(unit)
    compile_rs("oracle/adapter/windows.rs","win_unit","--test","-Lnative="+str(s),"-lstatic=efs",deps=())
    tests=run(s/"win_unit")
    phase["windows_path_unit"]=len(passed(tests))
    assert phase["windows_path_unit"] == unit.read_text().count("#[test]") > 0
    phase["matched_vectors"] = other.count("pub fn test_efs_")
    compile_rs("oracle/extra.rs","stock_extra")
    compile_rs("oracle/extra.rs","k_extra","--extern","exact_fs="+str(bridge),
               "-Lnative="+str(s),"-lstatic=efs",deps=("exact_grants","tempfile"))
    stock = run(s/"stock_extra")
    replay = run(s/"k_extra")
    (s/"extra.rust").write_text(stock)
    (s/"extra.k").write_text(replay)
    assert replay == stock, "extra IO transcript mismatch"
    phase["extra_observations"] = len(stock.splitlines())
    compile_rs("oracle/private.rs","k_create","--cfg","adapter","--extern","exact_fs="+str(bridge),
               "-Lnative="+str(s),"-lstatic=efs",deps=("exact_grants","tempfile"))
    creates=run(s/"k_create")
    assert creates==Path("oracle/private.txt").read_text()[Path("oracle/private.txt").read_text().index("pub fn test_efs_create_0"):]
    phase["private_creates"]=creates.count("pub fn test_efs_")
    compile_rs("oracle/admission.rs","admission","--extern","adapter="+str(bridge),
               "-Lnative="+str(s),"-lstatic=efs",deps=("exact_fs","exact_grants"))
    result=run(s/"admission").strip()
    seed, count, admitted = map(int, result.split()[1::2])
    assert count>=1_000_000 and 0<admitted<count
    phase["admission"]=dict(seed=seed,cases=count,admitted=admitted)
    print("Grant decisions",result,flush=True)
    compile_rs("oracle/wide.rs","wide","--extern","adapter="+str(bridge),
               "-Lnative="+str(s),"-lstatic=efs",deps=("exact_fs","libc","tempfile"))
    result=run(s/"wide").splitlines()
    seed, count = map(int, result[0].split()[1::2])
    lengths = [int(line.split()[0]) for line in result[1:]]
    assert sorted(lengths)==[2**32-1,2**32,2**32+1] and count>=1_000_000
    phase["normalization_windows"]=dict(seed=seed,cases=count,slash_lengths=lengths)
    print("Normalization windows",phase["normalization_windows"],flush=True)
    bypass()
    individual(Path(os.environ["K_BINDINGS"]))


def focused(program, roots):
    # A mutation needs only the declarations reachable from the selected
    # tests. Run every unmodified case on the full join before this pass.
    program = program.replace("@export_abi\n","")
    pieces = re.split(r"(?m)(?=^(?:pub )?(?:fn|const|record|sum) )", program)
    table = {}
    for part in pieces:
        hit = re.match(r"(?:pub )?(?:fn|const|record|sum) (\w+)", part)
        if hit and not hit[1].startswith("test_"):
            table[hit[1]] = part
    seen = set()
    todo = [roots]
    while todo:
        for name in re.findall(r"\b\w+\b",todo.pop()):
            if name in table and name not in seen:
                todo.append(table[name])
                seen.add(name)
    return "".join(part for name,part in table.items() if name in seen)+roots


def check():
    global phase, libs
    if sys.argv[1:] != ["k"]:
        binding_contract()
    snapshots = sorted(Path("../base/snapshot").glob("[0-9][0-9][0-9]"))
    report["base"] = {}
    for path in sorted(Path("vendor/base").rglob("*.lsrk")):
        matches = [d.name for d in snapshots if (d/path.name).is_file()
                   and (d/path.name).read_bytes() == path.read_bytes()]
        assert matches and matches[-1]==snapshots[-1].name, f"{path} differs from the newest base snapshot"
        print(path, "matches base", matches[-1], flush=True)
        report["base"][str(path)] = matches[-1]
    body = joined()
    (s/"efs.lsrk").write_text(body)
    report["source_sha256"] = hashlib.sha256(body.encode()).hexdigest()
    report["audit"]=audit(body)
    if sys.argv[1:]==["k"]:
        native()
        windows.check(run,s,rust,laser,phase,build_only=True)
        print(report["audit"])
        return
    if sys.argv[1:]==["windows"]:
        windows.check(run,s,rust,laser,phase,wasm=bool(shutil.which("wasm-ld")))
        return
    report["release_lto"]=os.environ["CARGO_PROFILE_RELEASE_LTO"]
    report["rustc"] = run("rustc", "--version", cwd=rust).strip()
    stock = run("cargo", "test", "--offline", "--locked", "--release", "-p", "exact-fs",
                "--message-format=json", cwd=rust)
    phase["passed"] = sum(map(int, re.findall(r"test result: ok. (\d+) passed", stock)))
    phase["tests"]=passed(stock)
    expected=sorted(re.findall(r"(?m)^#\[test\]\s*(?:#\[cfg\(unix\)\]\s*)?fn (\w+)",(rust/"fs/tests/seeded.rs").read_text()))
    assert phase["tests"] == expected and len(expected)==phase["passed"]>0
    libs = {}
    (s/"deps").mkdir(exist_ok=True)
    for name in (s/"deps").glob("*"):
        if name.is_symlink():
            name.unlink()
    for line in stock.splitlines():
        if line.startswith("{"):
            row = json.loads(line)
            for path in row.get("filenames", []):
                if path.endswith((".rlib",".so",".dylib")):
                    libs[row["target"]["name"]] = path
                    link = s/"deps"/Path(path).name
                    if not link.exists():
                        link.symlink_to(path)
    if sys.argv[1:] == ["generated"]:
        native()
        generated()
        bypass()
        return
    if sys.argv[1:] == ["adapter"]:
        native()
        integrate()
        return
    if sys.argv[1:] == ["oversize"]:
        # R12 probe at 2^32-byte public inputs. It fails today: see BLOCKERS.md.
        native()
        bridge = s/"libadapter.rlib"
        compile_rs("oracle/adapter/lib.rs",bridge,"--crate-type=rlib","--crate-name","efs_adapter",
                   deps=("exact_grants","libc","getrandom"))
        compile_rs("oracle/oversize.rs","oversize","--extern","adapter="+str(bridge),
                   "-Lnative="+str(s),"-lstatic=efs",deps=("exact_fs","exact_grants","libc","tempfile"))
        result = sp.run([s/"oversize"], text=True, capture_output=True)
        print(result.stdout, result.stderr, flush=True)
        assert result.returncode == 0, "oversize inputs differ from Rust"
        return
    if sys.argv[1:] == ["bench"]:
        native()
        compile_rs("oracle/bench.rs", "bench", "--cfg", "bench", "-Lnative="+str(s), "-lstatic=efs",deps=("exact_fs","libc"))
        return
    phase = steps["rung2"]
    win_module=s/"reference.rs"
    win_module.write_text(f'#[path="{rust}/fs/src/windows_path.rs"] mod reference;\n')
    os.environ["FS_WINDOWS_MODULE"]=str(win_module)
    compile_rs("oracle/vectors.rs", "vectors",deps=("exact_fs","exact_grants","tempfile","serde_json"))
    vectors = run(s/"vectors")+harvest()
    helpers = helper_source()
    body += "\n"+helpers
    prefix,rest = vectors.split("pub fn test_efs_seed_0",1)
    Path("oracle/vectors.txt").write_text(prefix.split("pub fn test_efs_resolve_0")[0])
    Path("oracle/operations.txt").write_text("pub fn test_efs_resolve_0"+prefix.split("pub fn test_efs_resolve_0")[1])
    Path("oracle/seeded.txt").write_text("pub fn test_efs_seed_0"+rest)
    vectors += private_vectors()
    phase["vectors"] = vectors.count("pub fn test_efs_")
    replay = s/"replay.lsrk"
    replay.write_text(body+"\n"+vectors.expandtabs(2))
    phase["audit"]=audit(replay.read_text())
    test = json.loads(run(laser,"test",replay,"--json"))
    assert set(test["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    assert test["ok"] and test["passed"] == phase["vectors"] + helpers.count("pub fn test_efs_") > 0
    phase.update(arms=test["arms"], passed=test["passed"], refused=[])
    print("Three arms",test["passed"],flush=True)
    if sys.argv[1:]==["quick"]:
        native()
        integrate()
        return
    def mutate(row):
        suite, label, old, new = row.split("\t")
        assert old in body, label
        mutant = s/("mutant"+str(rows.index(row))+".lsrk")
        tests = helpers if suite.startswith("private_") else vectors
        cases = [case for case in re.split(r"(?=^pub fn test_efs_)", tests, flags=re.M)
                 if case.startswith("pub fn test_efs_"+suite)]
        assert cases, suite
        selected = "".join(cases).expandtabs(2)
        if label=="publish before sync":
            selected+=re.search(r"(?m)^pub fn test_efs_private_cleanup.*\n(?:  .*\n)+",helpers)[0]
        # Pin the function when several declarations contain a snippet.
        scope = {"stream chunk":"efs_stream","N5 Unix inode guard":"efs_located", "C zero timeout":"efs_timeout", "A skipped escape cost":"efs_quote_size", "grant spelling":"efs_grant_components","m8 dot separator":"efs_anchor","doc pair":"efs_dispatch_error","unknown app":"efs_app_error","publish before sync":"efs_atomic","atomic rollback":"efs_atomic",
                 "regular source":"efs_create_step","guest redaction":"efs_guest",
                 "IO context":"efs_from_io","extension":"efs_extend","grant diagnostic":"efs_line_error","document atomic":"efs_doc_atomic"}
        if label in scope:
            start = body.index("fn "+scope[label]+"(")
            end = body.index("\n\n",start)
            assert old in body[start:end], label
            changed = body[:start]+body[start:end].replace(old,new,1)+body[end:]
        else:
            assert body.count(old)==1,label
            changed = body.replace(old,new,1)
        mutant.write_text(focused(changed,selected))
        result = json.loads(run(laser,"test",mutant,"--json",reject=True))
        assert result["failed"], label
        return label
    rows=Path("oracle/mutations.tsv").read_text().splitlines()
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=2) as pool:
        phase["refused"] = list(pool.map(mutate,rows))
    print("Mutations refused",len(phase["refused"]),flush=True)
    for target, key in [("native64","rung1"), ("wasm32","wasm")]:
        phase = steps[key]
        proof = json.loads(run(laser,"verify",s/"efs.lsrk","--target="+target,"--lean","--json"))
        assert proof["ok"] and proof["lean_certify_ok"]
        a = proof["lean_approved_sites"]
        phase.update(approved=a,residual=proof["lean_total_sites"]-a)
        print(target, "Lean",a,"approved",phase["residual"],"residual",flush=True)
        if key == "rung1":
            native()
        else:
            sysroot = Path(run("rustc","--print","sysroot",cwd=rust).strip())
            report["RUST_SYSROOT"]=str(sysroot)
            if not shutil.which("wasm-ld"):
                host = re.search(r"^host: (.+)$", run("rustc","-vV",cwd=rust), re.M)[1]
                bundled = sysroot/"lib"/"rustlib"/host/"bin"/"gcc-ld"
                if not (bundled/"wasm-ld").is_file():
                    phase["skipped"]="Wasm link and Node execution require wasm-ld"
                    print(phase["skipped"],flush=True)
                    continue
                os.environ["PATH"]=str(bundled)+os.pathsep+os.environ["PATH"]
                phase["linker"]="rustc bundled wasm-ld"
            else:
                phase["linker"]="wasm-ld on PATH"
            rt = next((sysroot/"lib/rustlib/wasm32-unknown-unknown/lib").glob("libcompiler_builtins-*.rlib"))
            run(laser,"build",replay,"--target=wasm32","--lean","--release","--wasm-ld-arg",rt,"--wasm-ld-arg=-zstack-size=1048576","-o",s/"efs.wasm")
            phase["passed"] = int(run("node","oracle/wasm.js",s/"efs.wasm").split()[-1])
            assert phase["passed"] == test["passed"]
    phase = report["windows"] = {"commands":[]}
    windows.check(run,s,rust,laser,phase,wasm="passed" in steps["wasm"])
    phase = steps["rung2"]
    print(run("python3", "-B", "oracle/sweep.py", "all"), flush=True)
    results = Path(os.environ["CARGO_TARGET_DIR"]) / "fs-sweep" / "summary.json"
    phase["kmutate"] = json.loads(results.read_text())
    print("kmutate", phase["kmutate"], flush=True)
    run("python3","-B","oracle/entry.py")
    phase["entry_bypass"]=json.loads((results.parent/"entries.json").read_text())
    phase = steps["integration"]
    phase["tree"] = run("cargo","tree","--offline","--locked","-i","exact-fs",cwd=rust).strip().replace(str(rust),"$RUST_TREE")
    phase["rung3"] = False
    print(phase["tree"])
    generated()
    integrate()


if sys.argv[1:] in (["windows"],["generated"],["bench"],["adapter"],["k"],["quick"],["oversize"]):
    check()
else:
    try:
        check()
    except Exception as e:
        report["failure"] = str(e)
        raise
    finally:
        report.pop("RUST_SYSROOT",None)
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
