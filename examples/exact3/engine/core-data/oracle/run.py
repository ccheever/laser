from adapter.install import integrated
from adapter.checks import original_checks
from harvest import harvest
from seeded import reject_faults
from shared_checks import build_shared, replay_shared, time_shared
from sweep_manifest import verify as verify_sweeps
from join import join, owner_source
from native import native_env, complete
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

scratch=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"core-data-oracle"
work=scratch/"work"
crate=work/"engine/core-data"
examples=crate/"examples"
laser = shutil.which(os.environ["LASER"])
assert laser, "LASER must name an executable"
abi = scratch/"bindings"
lib = scratch/"libcd.a"
os.environ["CD_HARNESS"]=str(Path("oracle").resolve())
os.environ["CD_ABI"] = str(abi/"data.rs")
cargo = ["--offline","--locked","-p","exact-core-data"]
report = dict(host=platform.platform(), rust_pin=os.getenv("EXACT3_PIN"),
              compiler_pin=os.getenv("K_PIN") or os.getenv("LASER_PIN"),
              compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
commands = []
def run(*args, reject=False, cwd=None, either=False):
    cmd = shlex.join(map(str,args)).replace(laser,"$LASER").replace(str(scratch.parent),"$CARGO_TARGET_DIR").replace(str(Path.cwd()),".")
    if cwd: cmd = 'ROOT="$PWD" && cd "$CARGO_TARGET_DIR/core-data-oracle/'+cwd.name+'" && '+cmd.replace("./oracle/","$ROOT/oracle/")
    commands.append(cmd)
    print(cmd, flush=True)
    def invoke(env=None):
        return subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=cwd,env=env)
    if args[:2]==(laser,'test'):
        with native_env() as env:
            report['native_test_link']='xcrun clang with SDK linker' if env else 'compiler default'
            p=invoke(env)
    else:
        p=invoke()
    if either: return p.returncode,p.stdout
    if bool(p.returncode)!=reject:
        raise RuntimeError(p.stdout[-4000:])
    return p.stdout

def example(source,name):
    shutil.copyfile("oracle/"+source+".rs", examples/(name+".rs"))

def digest(s):
    return hashlib.sha256(s.encode()).hexdigest()

def build():
    report["shared"]=build_shared(run,laser,scratch)
    proof=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    approved=proof["lean_approved_sites"]
    run(laser,"build",src,"--release","--lean","--static-lib",lib,"--emit-abi",abi)
    owner=scratch/"owner.lsrk"
    owner.write_text(owner_source())
    audit(owner.read_text())
    own=json.loads(run(laser,"verify",owner,"--lean","--json"))
    assert own["ok"] and own["lean_certify_ok"]
    report["owner"]=dict(source_sha256=digest(owner.read_text()),approved=own["lean_approved_sites"],
                         residual=own["lean_total_sites"]-own["lean_approved_sites"])
    run(laser,"build",owner,"--owner","CdBook","--release","--lean","--emit-abi",scratch/"ownerabi","--static-lib",scratch/"libowner.a")
    os.environ["CD_OWNER"]=str(scratch/"ownerabi/owner.rs")
    directory=Path("directory.lsrk")
    index_proof=json.loads(run(laser,"verify",directory,"--lean","--json"))
    assert index_proof["ok"] and index_proof["lean_certify_ok"]
    approved_index=index_proof["lean_approved_sites"]
    report["directory"]=dict(approved=approved_index,residual=index_proof["lean_total_sites"]-approved_index,
                             sources={p:digest(Path(p).read_text()) for p in ("directory.lsrk","index_types.lsrk")})
    run(laser,"build",directory,"--owner","CdDirectory","--release","--lean","--emit-abi",scratch/"indexabi","--static-lib",scratch/"libdirectory.a")
    os.environ["CD_DIRECTORY"]=str(scratch/"indexabi/directory.rs")
    if sys.argv[1:]==["build"]: return
    run("rustc","--edition=2021",Path("oracle/directory.rs").resolve(),"-L",scratch,"-lstatic=directory","-o",scratch/"dirtest",cwd=work)
    assert run(scratch/"dirtest").strip()=="CD_DIRECTORY 2"
    report["directory"]["owner_sessions"]=2
    from limited_directory import limited_directory
    limited_directory()
    report["directory"]["refusal_budget_bytes"]=256
    run("rustc","--edition=2021",Path("oracle/session.rs").resolve(),"-L",scratch,"-lstatic=owner","-o",scratch/"session",cwd=work)
    released=run(scratch/"session")
    slots=re.findall(r"^CD_DESTROYED (\d+)$",released,re.M)
    assert len(slots)==len(set(slots)) and {"0","1"}<=set(slots)
    report["rung1"]=dict(commands=commands.copy(),owner_sessions=len(slots),approved=approved,
                         residual=proof["lean_total_sites"]-approved)
    commands.clear()

def record(path,data):
    if sys.argv[1:]==["refresh"]:
        (scratch/Path(path).name).write_text(data)
    elif Path(path).read_text()!=data:
        (scratch/Path(path).name).write_text(data)
        raise ValueError(f"{path} differs from Rust, see {scratch}")

def coverage(calls):
    # These are Rust-facing entries. The tagged dispatchers call their
    # internal K projections. Root, poll and owner probes run separately.
    required={
      "members.rs":"index_member_count index_member_size index_copy_member index_visit_member index_put_member index_sweep_members index_issue_order",
      "kept.rs":"cd_kept_begin cd_kept_append cd_decode_for_account cd_extract_validators cd_valid_validator",
      "pages.rs":"cd_page_transition cd_page_valid cd_page_decide cd_page_flags",
      "pages/projection.rs":"cd_release_view owner_record_key owner_find_key owner_bytes cd_collect_projection cd_cache_project",
      "book.rs":"cd_due_choice cd_state index_number_ticket index_numbering_len index_ticket_pairs",
      "lib.rs":"index_bind_plan index_signature index_fetch_row index_assignments index_reserve_live index_put_live index_get_live index_take_live index_live_len index_live_ids index_live_at",
      "mutations.rs":"owner_staged cd_sort_cancelled cd_conclude cd_work_kind",
      "mutations/due.rs":"owner_open owner_set owner_first_at owner_first_kind owner_first_id",
      "members/sweeps.rs":"cd_order cd_need_roots cd_sweep_swaps index_bind_plan index_signature",
      "polls.rs":"cd_beat_after cd_poll_event cd_poll_next cd_poll_find",
      "terminal_reload.rs":"cd_reload_flags cd_reload_snapshot cd_extract_settled_resources cd_drain_live_tickets cd_set_initial_terminal_surface cd_queued_work_count",
      "terminal_surface.rs":"cd_terminal_dispatch cd_terminal_default owner_link_terminal owner_terminal_count owner_terminal_rows_copy owner_terminal_contains owner_sample_len owner_read_terminal owner_replace_terminal",
      "viewport.rs":"cd_schema_names owner_link_terminal owner_terminal_rows_copy owner_terminal_contains cd_viewport_dispatch cd_viewport_from_points cd_viewport_from_env cd_viewport_resize cd_viewport_with_host_body",
      "host_facts.rs":"cd_schema_names owner_link_terminal owner_terminal_rows_copy owner_terminal_contains cd_host_default_text cd_host_route cd_host_is_host_resource cd_host_surface_name cd_host_reads_window cd_project_time cd_project_delivery cd_project_activities cd_project_surface cd_project_page cd_surface_slot cd_plan_reads_surface cd_validate_surface_status cd_host_shape",
    }
    seen=set().union(*calls.values())
    assert all(set(v.split())<=seen for v in required.values()), required
    src=reference/"src"
    with Path("coverage.csv").open() as f:
        rows=list(csv.DictReader(f))
    actual=set()
    for row in rows:
        path=tree/row["rust_path"]
        assert path not in actual and int(row["rust_lines"])==path.read_bytes().count(b"\n"),path
        assert path.read_bytes()==(work/row["rust_path"]).read_bytes(),path
        actual.add(path)
        if path.name=="tests.rs":
            assert (row["kind"],row["status"],row["rung"])==("test","replayed","2")
        elif str(path.relative_to(src)) in required:
            assert (row["status"],row["rung"])==("partial","2")
        else:
            assert row["status"]=="partial" and row["rung"] in ("1","2")
    assert actual==set(src.rglob("*.rs"))
    return {k:v.split() for k,v in required.items()}

def platform_checks():
    example_path=work/"motion/examples/core_data_platform.rs"
    example_path.parent.mkdir(exist_ok=True)
    assert not example_path.exists()
    shutil.copyfile("oracle/platform.rs",example_path)
    try:
        run("cargo","rustc","--offline","--locked","-p","exact-motion","--example","core_data_platform","--","-L",scratch,"-l","static=cd",cwd=work)
        result=run(scratch.parent/"debug/examples/core_data_platform")
        scalars,mappings,n,diffs,ulp=map(int,re.search(r"CD_PLATFORM (\d+) (\d+) (\d+) (\d+) (\d+)",result).groups())
        assert scalars==0x110000-0x800 and mappings==scalars*2 and n==8206
        report["platform"]=dict(commands=commands.copy(),whitespace_scalars=scalars,case_mappings=mappings,
                                floor_libm_cases=n,floor_native_differences=diffs,max_ulp=ulp)
        commands.clear()
    finally:
        example_path.unlink()

def check():
    report["shared"].update(replay_shared(run,laser,scratch,work,cargo,example,raw))
    report["shared"]["commands"]=commands.copy()
    commands.clear()
    platform_checks()
    example("vectors","core_vectors")
    vectors=run("cargo","run","--quiet",*cargo,"--example","core_vectors",cwd=work)
    at=vectors.index("pub fn test_cd_surface_0")
    for file,data in [("vectors",vectors[:at]),("schemas",vectors[at:])]:
        assert len(data.splitlines())<=1500
        record("oracle/"+file+".lsrk",data)
    hosted_vectors=harvest(run,work,crate,reference,record)
    if sys.argv[1:]==["refresh"]: return
    portable_vectors,question_vectors=vectors.split("pub fn test_cd_question_0",1)
    vectors+=hosted_vectors
    test=scratch/"replay.lsrk"
    test.write_text(raw+vectors)
    verdict=json.loads(run(laser,"test",test,"--json","--native-timeout-ms","3600000"))
    complete(verdict,test)
    assert verdict["ok"] and verdict["passed"]==(raw+vectors).count("pub fn test_")>0
    refused=reject_faults(run,laser,scratch,raw,vectors)
    report["rung2"]=dict(commands=commands.copy(),vectors_sha256=digest(vectors),
                          passed=verdict["passed"],arms=verdict["arms"],mutations=refused)
    commands.clear()
    wasm=scratch/"cd.wasm"
    test=scratch/"portable.lsrk"
    test.write_text(portable+portable_vectors)
    run(laser,"build",test,"--target=wasm32","--release","--lean","-o",wasm)
    n=int(run("node","oracle/wasm.js",wasm))
    assert n==portable_vectors.count("pub fn test_cd_")
    hosted=scratch/"replay.wasm"
    run(laser,"build",scratch/"replay.lsrk","--target=wasm32","--release","--lean",
        "-o",hosted)
    total=int(run("node","oracle/wasm.js",hosted,"all"))
    assert total==verdict["passed"]
    report["wasm32"]=dict(commands=commands.copy(),passed=n,full_replay=total)
    commands.clear()
    report["differential"]=original_checks(run,work,crate,reference,scratch)
    report["differential"]["commands"]=commands.copy()
    commands.clear()
    counts,calls,killed,edges,altered,changed=integrated(run,work,crate,reference,scratch)
    report["rung3"]=dict(commands=commands.copy(),partial_overlay_passes=counts,reserve_refusals=["wrapper error","returned false"],skip_faults_rejected=killed,successful_answers_checked=altered,independent_changes=changed,audit_edges=edges,bindings_exercised=calls,required_by_file=coverage(calls),complete=False)
    report["rung2"]["dependency_tests"]=raw.count("pub fn test_")
    report["overflow_checks"]=[dict(debug_assertions=d,overflow_checks=not d,
                                    result="wrapped" if d else "panic before write") for d in [False,True]]
    report["sweeps"]=verify_sweeps(report["compiler_pin"])
    (scratch/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    print("Evidence written to",scratch/"evidence.json")

def bench():
    example("bench","core_clocks")
    run("cargo","rustc","--release",*cargo,"--example","core_clocks","--","-L",scratch,"-l","static=cd",cwd=work)
    samples=run(Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/core_clocks")
    print(samples)
    (scratch/"bench.csv").write_text(samples)
    generated=Path(os.environ["CD_OWNER"]).read_text()
    measured=scratch/"measured.rs"
    measured.write_text(generated.replace("impl Session {","impl Session { pub fn owner_bytes(&self)->usize {self.layout.size()}"))
    os.environ["CD_MEASURE_OWNER"]=str(measured)
    example("tree","core_tree")
    try:
        run("cargo","rustc","--release",*cargo,"--example","core_tree","--","-L",scratch,"-l","static=owner",cwd=work)
        samples=run(Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/core_tree")
        print(samples)
        (scratch/"tree.csv").write_text(samples)
    finally:
        (examples/"core_tree.rs").unlink(missing_ok=True)

def vendor_check():
    # A standalone crate archive has no sibling tree. Keep its pinned
    # file inventory and digests independently of the joined library.
    root=Path("../../base/snapshot")
    snapshots=sorted((p for p in root.glob("[0-9]*") if p.is_dir()),reverse=True)
    expected={Path(path):h for h,path in (line.split() for line in Path("oracle/base.sha256").read_text().splitlines())}
    assert set(expected)=={f for f in Path("vendor/base").rglob("*") if f.is_file()}
    for file,h in sorted(expected.items()):
        version=file.parts[2]
        data=file.read_bytes()
        rel=file.relative_to(Path("vendor/base")/version)
        matches=[p.name for p in snapshots if (p/rel).is_file() and (p/rel).read_bytes()==data]
        print(file, "matches", matches if snapshots else "pinned manifest "+version,flush=True)
        assert hashlib.sha256(data).hexdigest()==h,file
        # An unrelated release may republish identical bytes under a new number.
        if snapshots: assert matches and matches[0]==snapshots[0].name,file
    files=sorted(Path("vendor").rglob("*.lsrk"))
    if Path("../../engine/core-eval").is_dir():
        for file in files:
            if file.parts[1]=="base": continue
            upstream=Path("../..")/file.relative_to("vendor")
            assert upstream.read_bytes()==file.read_bytes(),file
    return dict(files=len(files),base_files=len(expected),snapshot=snapshots[0].name if snapshots else version,
                manifest_sha256=digest(Path("oracle/base.sha256").read_text()))

report["vendor"]=vendor_check()
portable=join(Path("order").read_text().split())
raw=portable+join(Path("hosted").read_text().split())
def audit(program):
    names=re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const) (\w+)",program)
    assert len(set(names))==len(names)
    assert "Slice[i64]" not in program
    for line in program.splitlines():
        if ".eq_at(" in line: assert re.search(r'\.eq_at\([^,]+,\s*b"',line),line
        assert not re.search(r'\bf32\b.*\d+\.\d+\s*[-+*/]',line),line
    assert max(map(int,re.findall(r'FixedArray\[\w+, *(\d+)',program)),default=0)<=16384
    return set(names)
declared=audit(raw)
called=set(re.findall(r"\b((?:cd_|ce_|base_|plan_|num_)\w+)\(",raw))
assert not called-declared, sorted(called-declared)
src=scratch/"data.lsrk"
src.write_text(raw)
report["source_sha256"]=digest(raw)
if sys.argv[1:]==["build"]:
    build()
    sys.exit()
assert sys.argv[1:] in ([],["refresh"],["bench"],["all"])
assert report["compiler_pin"] and report["rust_pin"], "set K_PIN (or LASER_PIN) and EXACT3_PIN"
tree=Path(os.environ["RUST_TREE"]).resolve()
reference=tree/"engine/core-data"
assert (reference/"src/lib.rs").exists()
if work.exists(): shutil.rmtree(work)
shutil.copytree(tree,work,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
examples.mkdir(exist_ok=True)
report["rustc"]=run("rustc","--version",cwd=work).strip()
toolchain=re.search(r'channel\s*=\s*"([^"]+)"',(work/"rust-toolchain.toml").read_text())
assert toolchain and report["rustc"].split()[1]==toolchain[1], report["rustc"]
build()
if sys.argv[1:] in (["bench"],["all"]):
    bench()
    shared_times=time_shared(run,scratch,work,cargo,example)
    report["bench"]=dict(commands=commands.copy(),files=["bench.csv","tree.csv","shared.csv"],shared=shared_times)
    commands.clear()
if sys.argv[1:]!=["bench"]: check()
