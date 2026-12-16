"""Compare the original catalogue entry points with the K library."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd().parent
sys.path.insert(0, str(root / "oracle"))
import compiler_guard
import native_report
from projections import selected
import recipe_tests
import store_tests
import prune_tests
import machine_tests
import lifecycle_tests
import io_tests
import audit_tests
import rule_tests
import normalize_tests
import record_tests
import hourly_tests
import tier_tests
import handover_tests
import runtime_tests
import host_build_tests
import publisher_tests
import destinations_tests
import select_tests
import watch_tests
import home_tests
import chain_tests
import read_policy_tests
import resident_tests
import wrapper_tests
import compile_tests
import configuration_tests
import plan_tests
import fresh_tests
import cargo_rows_tests
import metadata_tests
import audit_generated
import location_tests
import directive_tests
import visit_tests
import walk_tests

work = Path(os.environ["AT_WORK"]).resolve()
tree = work / "exact3"
vectors = Path("oracle/vectors.jsonl")
env = os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"] = env["AT_SDKROOT"]


def stage_store(folder):
    # The large-read fixture needs an explicit Wasm stack size. Update 6
    # excludes linker flags for modules with arena loans. This consumer
    # uses only the single-row operations. Keep the provider declarations
    # verbatim and test the complete arena API separately without flags.
    provider=(root/"shared/store_rows.lsrk").read_text()
    body=selected(provider,"at_store_row at_store_try_disable")
    (folder/"store_rows.lsrk").write_text('from "types.lsrk" import AtStore\n'+body)


def resident_providers():
    wait=(root/"shared/resident_wait.lsrk").read_text()
    return ('from "types.lsrk" import AtResidentInputs\n'
            +wait[wait.index("// The waiting callback"):]+"\n"
            +selected((root/"shared/resident_inputs.lsrk").read_text(),"at_resident_reopen"))


def read_providers():
    return ('from "types.lsrk" import AtReadFiles\n'+selected((root/"shared/read_files.lsrk").read_text(),"at_read_files_new at_read_files_action"))


def source():
    # Keep arena functions internal to K. A pub function flattened into
    # the root would also be exposed to the Wasm host.
    parts = [selected(Path(x).read_text(),"base_scalar base_validate BASE_PAGES BASE_FLAGS base_flags base_whitespace") if x=="../vendor/base/text.lsrk" else Path(x).read_text() for x in Path("order").read_text().splitlines()
             if not x.startswith(("../shared/","../vendor/web-bake/")) and x not in ("audit_plan.lsrk","fresh.lsrk","metadata.lsrk","cargo_rows.lsrk")]
    parts.insert(0,selected((root/"catalogue_inputs/recipe.lsrk").read_text(),"at_ci_equal at_catalogue_declared"))
    parts.insert(0,selected((root/"shared/device_wrapper.lsrk").read_text(),"at_wrapper_valid"))
    parts.insert(0,(root/"shared/publication.lsrk").read_text())
    parts.insert(0,(root/"shared/restore.lsrk").read_text())
    parts.insert(0,selected((root/"shared/building.lsrk").read_text(),"at_building_new at_building_release"))
    parts.insert(0,selected((root/"shared/lock.lsrk").read_text(),
                            "AtStoreLock at_lock_new at_lock_opened at_lock_acquired at_lock_take"))
    parts.insert(0,'from "store_rows.lsrk" import at_store_row, at_store_try_disable')
    parts.insert(1,resident_providers())
    parts.insert(1,read_providers())
    parts.insert(1,publisher_tests.providers())
    parts.insert(1,select_tests.providers())
    parts.insert(1,watch_tests.providers())
    parts.insert(1,selected((root/"shared/home_configs.lsrk").read_text(),"at_home_mode at_home_name at_home_link"))
    parts.insert(1,selected((root/"catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"))
    body="\n".join(parts)
    pattern=r'^from "types\.lsrk" import ([^\n]+)\n'
    imports=sorted({k.strip() for group in re.findall(pattern,body,re.M) for k in group.split(',')})
    body=re.sub(pattern,'',body,flags=re.M)
    if imports:
        body='from "types.lsrk" import '+", ".join(imports)+"\n"+body
    return re.sub(r"^(?:  )+", lambda m: "\t"*(len(m[0])//2), body, flags=re.M)


def cases():
    rows = [json.loads(line) for line in vectors.read_bytes().splitlines()]
    assert {r["entry"] for r in rows if "entry" in r} == set(range(5))
    result = []
    for i, r in enumerate(rows):
        if r.get("store")=="io":
            result.append(io_tests.case(i,r))
            continue
        if r.get("store")=="root":
            result.append(machine_tests.case(i,r))
            continue
        if r.get("store")=="prune":
            result.append(prune_tests.case(i,r))
            continue
        if "store" in r:
            result.append(store_tests.case(i,r))
            continue
        if "argv" in r:
            result.append(recipe_tests.case(i,r))
            continue
        message = r["message"].encode()
        n, entry = len(message), r["entry"]
        text = 'b"' + ''.join(f"\\x{v:02x}" for v in message) + '"'
        call = f"at_catalogue_remote(entry: {entry}, edit result: words.as_mut_slice().take_mut(2), edit dst: buf.as_mut_slice().take_mut("
        result.append(f"""pub fn test_at_catalogue_{i}() -> bool:
	facets fuel
	var words: FixedArray[u32, 3]=fixed_new()
	var buf: FixedArray[u8, {n+1}]=fixed_new()
	for j in 0..<3: words[j]=81
	for j in 0..<{n+1}: buf[j]=62
	for j in 0..<{n}:
		if {call}j))!=-{n}: return false
	if at_catalogue_remote(entry: {entry}, edit result: words.as_mut_slice().take_mut(1), edit dst: buf.as_mut_slice())!=0: return false
	for j in 0..<3:
		if words[j]!=81: return false
	for j in 0..<{n+1}:
		if buf[j]!=62: return false
	if {call}{n}))!={n}: return false
	if buf[{n}]!=62 or words[2]!=81: return false
	return words[0]=={r['tag']} and words[1]==0 and buf.as_slice().eq_at(0,{text})
""")
    result.append("""pub fn test_at_catalogue_invalid() -> bool:
	facets fuel
	var words: FixedArray[u32, 2]=fixed_new()
	var dst: FixedArray[u8, 64]=fixed_new()
	words[0]=91
	dst[0]=93
	if at_catalogue_remote(entry: 5, edit result: words.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	if at_catalogue_remote(entry: 4294967295, edit result: words.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	return words[0]==91 and dst[0]==93
""")
    result.append(recipe_tests.malformed())
    result.extend(store_tests.boundaries())
    result.extend(prune_tests.boundaries())
    result.extend(machine_tests.boundaries())
    result.extend(io_tests.boundaries())
    result.extend(lifecycle_tests.stream())
    result.extend(lifecycle_tests.policy())
    result.extend(lifecycle_tests.messages())
    result.extend(audit_tests.cases())
    result.extend(rule_tests.cases())
    result.extend(normalize_tests.cases())
    result.extend(record_tests.cases())
    result.extend(hourly_tests.cases())
    result.extend(tier_tests.cases())
    result.extend(handover_tests.cases())
    result.extend(runtime_tests.cases())
    result.extend(host_build_tests.cases())
    result.extend(publisher_tests.cases())
    result.extend(destinations_tests.cases())
    result.extend(select_tests.cases())
    result.extend(watch_tests.cases())
    result.extend(home_tests.cases())
    result.extend(chain_tests.cases())
    result.extend(read_policy_tests.cases())
    result.extend(resident_tests.cases())
    result.extend(wrapper_tests.cases())
    result.extend(compile_tests.cases())
    result.extend(configuration_tests.cases())
    result.extend(location_tests.cases())
    result.extend(directive_tests.cases())
    result.extend(visit_tests.cases())
    result.extend(walk_tests.cases())
    return "\n".join(result), len(result)


def native(folder, strict=True):
    tests, n = cases()
    shutil.copyfile(root / "types.lsrk", folder / "types.lsrk")
    stage_store(folder)
    (folder/"catalogue_test.lsrk").write_text(source()+"\n"+tests)
    native_report.run(folder, env, "catalogue_test.lsrk", n)
    if strict:
        print("catalogue_test.lsrk", n, "passed on all three arms", flush=True)
    return n


def build(name, args):
    cmd = [env["LASER"], "build", name, "--release", "--lean", *args]
    p = subprocess.run(cmd, cwd=work, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(name+".log")).write_text(p.stdout)
    if p.returncode:
        raise RuntimeError(p.stdout[:1550])
    m = re.search(r"LEAN (\d+)/(\d+)", p.stdout)
    ok, all_sites = map(int, m.groups())
    return dict(command=" ".join(["laser", *cmd[1:]]), approved=ok, residual=all_sites-ok)


def rust(linked):
    name = "at_catalogue_linked" if linked else "at_catalogue_reference"
    target = tree / "apple/tool/examples" / (name+".rs")
    original = Path("oracle/reference.rs").read_text()
    if linked:
        module = tree / "apple/tool/src/build/at_catalogue_remote.rs"
        shutil.copyfile("oracle/adapter/remote.rs", module)
        original = original.replace("build/catalogue_remote.rs", "build/at_catalogue_remote.rs")
        original += '\n#[path = ' + json.dumps(str(work/"abi/catalogue.rs")) + '] mod at_bridge;\n'
    build_dir = tree/"apple/tool/src/build"
    original += Path("oracle/recipes.rs").read_text()
    tests = (build_dir/"catalogue_tests.rs").read_text()
    a = tests.index("    let override_config = format!(", tests.index("fn catalogue_local_compile_keeps_"))
    b = tests.index("    let mut seed = args.clone();",a)
    seed = "{\n"+tests[a:b]+'    recipe_input("workspace",args);\n}'
    (target.parent/"at_catalogue_seed.in").write_text(seed)
    if linked:
        original += Path("oracle/adapter/recipes.rs").read_text()
    else:
        body = (build_dir/"catalogue.rs").read_text()
        for begin, end in [("fn cargo_options_end(", "pub(super) fn force_build_directory("),
                           ("fn flag<'a>(", "#[cfg(test)]")]:
            start = body.index(begin)
            original += body[start:body.index(end,start)]
        original += Path("oracle/recipe_reference.rs").read_text()
    store=(build_dir/"catalogue_store.rs").read_text()
    original += store[store.index("const ARCHIVE:"):store.index("pub(super) struct Store")]
    original += Path("oracle/store.rs").read_text()
    test=tests[tests.index("fn catalogue_store_reuses_and_repairs_an_archive()"):]
    key=re.search(r'    let key = .*?;',test)[0]
    before,after=re.findall(r'fs::write\(.*?, (b"[Oo]riginal")\)',test[:test.index("\n}")])
    (target.parent/"at_store_inputs.in").write_text("{"+key+"(key,"+before+","+after+")}")
    if linked:
        original += Path("oracle/adapter/store.rs").read_text()
    else:
        original += "use sha2::{Digest, Sha256};\n"
        original += store[store.index("fn check(entry:"):store.index("pub(super) fn lock(path:")].replace("pub(super) fn build_lock","fn build_lock")
        branch=store[store.index("if name.len()"):store.index("            let path = entry.path()")]
        original += "fn entry_key(name:&std::ffi::OsStr)->bool {"+branch.replace("continue;","return false;")+"true}\n"
    case=tests[tests.index("fn catalogue_store_evicts_oldest_entries_at_its_byte_limit()"):]
    letters=re.search(r'for letter in (\[.*?\])',case)[1]
    source_data=re.search(r'fs::write\(&source, (b".*?")\)',case)[1]
    (target.parent/"at_evict_inputs.in").write_text(letters+".iter().enumerate().map(|(i,s)|(s.repeat(64),10+i as i64,0u32,Some("+source_data+".len() as u64))).collect::<Vec<_>>()")
    original += Path("oracle/prune.rs").read_text()
    original += "impl Store {\n"
    if linked:
        original += Path("oracle/adapter/prune.rs").read_text()
    else:
        start=store.index("    fn prune(&self,")
        original += store[start:store.index("\n}",start)]
    original += "\n}\n"
    if not linked:
        original += store[store.index("const MAX_ENTRIES:"):store.index("const ARCHIVE:")]
    original += Path("oracle/machine.rs").read_text()
    if linked:
        original += Path("oracle/adapter/machine.rs").read_text()
        original += "fn machine_location(mac:bool)->Result<(PathBuf,u64)> {machine_root(mac,machine_read)}\n"
    else:
        # In the second copy only the platform constant changes.
        methods=store[store.index("    pub(super) fn new(root:"):store.index("    // The stripe lock")]
        fields=store[store.index("pub(super) struct Store"):store.index("impl Store {")]
        limit=store[store.index("pub(super) const MAX_BYTES"):store.index("const MAX_ENTRIES:")]
        for scope in ("local","other"):
            original += "mod "+scope+" { use super::{PathBuf,Result}; use ::std::sync::Once;\n"
            original += "mod std {pub mod env {pub fn var_os(key:&str)->Option<::std::ffi::OsString> {crate::machine_read(key)}}}\n"
            body=methods if scope=="local" else methods.replace('cfg!(target_os = "macos")','!cfg!(target_os = "macos")')
            original += limit+fields+"impl Store {\n"+body+"}\n"
            original += "pub fn get()->Result<(PathBuf,u64)> { Store::machine().map(|s|(s.root,s.bytes)) } }\n"
        original += 'fn machine_location(mac:bool)->Result<(PathBuf,u64)> {if mac==cfg!(target_os="macos"){local::get()}else{other::get()}}\n'
    original += "mod file_cases {\n"+Path("oracle/store_io.rs").read_text()
    activate=store[store.index("pub(super) fn activate_catalogue("):store.index("pub(super) fn build_into(")]
    if linked:
        original += "use crate::at_bridge;\n"+Path("oracle/adapter/io.rs").read_text()
        original += activate.replace("fs::rename(pending, publication)", "rename_store(pending, publication)")
    else:
        original += store[store.index("pub(super) fn lock(path:"):]+activate
    original += "\n}\n"
    target.write_text(original)
    cmd = ["cargo","rustc","--offline","--locked","-p","exact-apple-tool","--example",name,
           "--message-format=json","--","-C","opt-level=3","-C","debug-assertions=no"]
    if linked:
        cmd += ["-L",f"native={work}","-l","static=catalogue"]
    proc = subprocess.run(cmd, cwd=tree, capture_output=True, text=True)
    stream = [json.loads(line) for line in proc.stdout.splitlines()]
    log = work/(name+".log")
    log.write_text(proc.stderr + "\n".join(line["message"]["rendered"] for line in stream
                                            if line["reason"]=="compiler-message"))
    if proc.returncode:
        raise RuntimeError(log.read_text()[-1850:])
    binary, = [line["executable"] for line in stream if line.get("executable") and line["target"]["name"]==name]
    actual = subprocess.check_output([binary], cwd=tree)
    (work/(name+".jsonl")).write_bytes(actual)
    return actual, " ".join(cmd).replace(str(work),"$AT_WORK")


def trial(folder):
    # Reuse all committed test bodies. Only the unmodified program
    # needs the slower three-backend comparison.
    tests,n=cases()
    names=re.findall(r"^pub fn (test_at_\w+)\(",tests,re.M)
    assert len(names)==len(set(names))==n
    shutil.copyfile(root/"types.lsrk",folder/"types.lsrk")
    program=source()+"\n"+tests.replace("pub fn test_","@export_abi\npub fn test_")
    stage_store(folder)
    (folder/"trial.lsrk").write_text(program)
    (folder/"cache").mkdir()
    subprocess.run([env["LASER"],"build","trial.lsrk","--release","--lean","--static-lib","libtrial.a",
                    "--emit-abi","abi"],cwd=folder,env=dict(env,LASER_CACHE_DIR=str(folder/"cache")),
                   check=True,stdout=subprocess.DEVNULL)
    c=['#include "trial.h"','int main(void) { bool value;']
    c.extend(f"value=false; if(laser_{name}(&value) || !value) return 1;" for name in names)
    (folder/"all.c").write_text("\n".join(c+["return 0; }"]))
    subprocess.run(["cc","-std=c11","-Iabi","all.c","libtrial.a","-lm","-o","all"],cwd=folder,check=True)
    try:
        subprocess.run([folder/"all"],cwd=folder,check=True,timeout=15)
    except subprocess.TimeoutExpired:
        name="stalled-"+hashlib.sha256(program.encode()).hexdigest()+".lsrk"
        (work/name).write_text(program)
        raise


def fingerprint(unit):
    if unit in ("audit_plan.lsrk","fresh.lsrk","metadata.lsrk","cargo_rows.lsrk"):
        # The audit is a separate module because it imports arena readers.
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            folder=Path(tmp)
            suite,name=(cargo_rows_tests,"cargo_rows_test.lsrk") if unit=="cargo_rows.lsrk" else (metadata_tests,"metadata_test.lsrk") if unit=="metadata.lsrk" else (fresh_tests,"fresh_test.lsrk") if unit=="fresh.lsrk" else (plan_tests,"plan_test.lsrk")
            n=suite.stage(folder)
            staged=(folder/name).read_text()
            body=Path(unit).read_text().replace("@export_abi\n","").replace("pub fn ","fn ")
            assert staged.count(body)==1
            deps={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in folder.glob("*.lsrk") if p.name!=name}
            if unit=="cargo_rows.lsrk":
                for p in [Path("oracle/cargo_rows_tests.py"),Path("oracle/cargo_rows_once.py"),Path("oracle/cargo_rows_vectors.jsonl")]:
                    deps[str(p)]=hashlib.sha256(p.read_bytes()).hexdigest()
            if unit=="metadata.lsrk":
                for p in [*Path("../vendor/web-bake").glob("*.lsrk"),Path("../shared/cargo_messages.lsrk"),Path("oracle/metadata_tests.py"),Path("oracle/metadata_vectors.jsonl"),Path("oracle/metadata_once.py")]:
                    deps[str(p)]=hashlib.sha256(p.read_bytes()).hexdigest()
            return dict(source_sha256=hashlib.sha256(Path(unit).read_bytes()).hexdigest(),
                        providers=deps, **compiler_guard.identity(),
                        tests_sha256=hashlib.sha256(staged.replace(body,"").encode()).hexdigest(),
                        comparisons=n)
    tests, n = cases()
    blocks = re.split(r"(?=^pub fn test_at_)",tests,flags=re.M)
    assert len(blocks)==n+1
    calls = re.findall(r"^pub fn (at_\w+)\(",Path(unit).read_text(),re.M)
    bodies = [b for b in blocks if any(c+"(" in b for c in calls)]
    assert bodies,unit
    deps = ["../types.lsrk", "../shared/store_rows.lsrk", "../shared/publication.lsrk",
            "../shared/restore.lsrk", "../shared/building.lsrk", "../shared/lock.lsrk",
            "../catalogue_inputs/recipe.lsrk"]
    deps.extend(p for p in Path("order").read_text().splitlines() if p.startswith("../vendor/") and not p.startswith("../vendor/web-bake/"))
    if unit=="configuration.lsrk": deps.extend(["hourly.lsrk","dependency_path.lsrk"])
    if unit=="arguments.lsrk": deps.extend(["runtime.lsrk","compile.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="prune.lsrk": deps.append("store.lsrk")
    if unit=="compile.lsrk": deps.extend(["arguments.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="wrapper.lsrk": deps.extend(["../shared/device_wrapper.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="resident.lsrk": deps.extend(["../shared/resident_inputs.lsrk","../shared/resident_wait.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="read_policy.lsrk": deps.extend(["../shared/read_files.lsrk","../catalogue_inputs/loader.lsrk","arguments.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="chain.lsrk": deps.extend(["../catalogue_inputs/loader.lsrk","normalized_path.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="home.lsrk": deps.extend(["../catalogue_inputs/loader.lsrk","read_policy.lsrk","../shared/home_configs.lsrk","../shared/read_files.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="watch.lsrk": deps.extend(["../catalogue_inputs/loader.lsrk","../shared/dir_watch.lsrk","../shared/watched_directory.lsrk","../shared/watched_symlink.lsrk","dependency_path.lsrk"])
    if unit=="select.lsrk": deps.extend(["../catalogue_inputs/keys.lsrk","arguments.lsrk","dependency_path.lsrk"])
    if unit=="destinations.lsrk": deps.extend(["../catalogue_inputs/loader.lsrk","read_policy.lsrk","audit_location.lsrk","dependency_path.lsrk"])
    if unit=="publisher.lsrk": deps.extend(["../shared/outcome.lsrk","dependency_path.lsrk"])
    if unit=="host_build.lsrk": deps.extend(["audit_location.lsrk","dependency_path.lsrk"])
    if unit=="runtime.lsrk": deps.extend(["arguments.lsrk","dependency_path.lsrk"])
    if unit=="handover.lsrk": deps.extend(["audit_location.lsrk","dependency_path.lsrk"])
    if unit=="tier.lsrk": deps.extend(["audit_location.lsrk","dependency_path.lsrk"])
    if unit=="audit_walk.lsrk": deps.extend(["audit_visit.lsrk","../catalogue_inputs/loader.lsrk","dependency_path.lsrk"])
    if unit=="audit_visit.lsrk": deps.extend(["../catalogue_inputs/loader.lsrk","dependency_path.lsrk"])
    if unit=="audit_location.lsrk": deps.append("dependency_path.lsrk")
    inputs = {p: hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in deps}
    return dict(source_sha256=hashlib.sha256(Path(unit).read_bytes()).hexdigest(),
                providers=inputs, **compiler_guard.identity(),
                tests_sha256=hashlib.sha256("\n".join(b.rstrip("\n") for b in bodies).encode()).hexdigest(),
                comparisons=len(bodies))


def mutations():
    ledger = Path("oracle/sweeps.json")
    saved = json.loads(ledger.read_text()) if ledger.exists() else {}
    results = {}
    previous = set(work.glob('stalled-*.lsrk'))
    for unit in Path("order").read_text().splitlines():
        if unit.startswith(("../vendor/", "../shared/")):
            continue
        identity=fingerprint(unit)
        known=saved.get(unit,{})
        if all(known.get(k)==v for k,v in identity.items()):
            results[unit]=known
            continue
        output = work/(unit+".tsv")
        output.unlink(missing_ok=True)
        check = "cargo_rows_once.py" if unit=="cargo_rows.lsrk" else "metadata_once.py" if unit=="metadata.lsrk" else "fresh_once.py" if unit=="fresh.lsrk" else "plan_once.py" if unit=="audit_plan.lsrk" else "check.py once"
        if unit in ("handover.lsrk","runtime.lsrk","host_build.lsrk","publisher.lsrk","destinations.lsrk","select.lsrk","watch.lsrk","home.lsrk","chain.lsrk","remote.lsrk","store.lsrk","prune.lsrk","arguments.lsrk","read_policy.lsrk","resident.lsrk","wrapper.lsrk","compile.lsrk","configuration.lsrk","audit_walk.lsrk","tier.lsrk","hourly.lsrk","audit_visit.lsrk","audit_location.lsrk","audit_directives.lsrk","dependency_path.lsrk","normalized_path.lsrk","dependency_rule.lsrk","audit_environment.lsrk","machine.lsrk","store_io.lsrk","lifecycle.lsrk","message.lsrk","stream.lsrk"):
            check = "focus.py " + unit
        cmd = ["kmutate", "catalogue/"+unit, "--root", ".", "--seed", "1",
               "--max", "40", "--jobs", "1", "--out", output, "--run",
               'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cd catalogue && python3 -B oracle/'+check]
        status = subprocess.call(cmd, cwd=root)
        if set(work.glob('stalled-*.lsrk'))-previous:
            raise RuntimeError('stalled mutation in '+unit)
        if status not in (0, 1):
            raise RuntimeError("mutation runner failed")
        rows = list(csv.DictReader(output.open(), delimiter="\t", quoting=csv.QUOTE_NONE))
        def key(r):
            return tuple(r[col] for col in ("file", "line", "was", "became"))
        known = csv.DictReader(Path("mutation-survivors.tsv").open(), delimiter="\t", quoting=csv.QUOTE_NONE)
        allowed = Counter(key(r) for r in known if r["file"]=="catalogue/"+unit and r["reason"].strip())
        actual = Counter(key(r) for r in rows if r["result"]=="SURVIVED")
        if not 0 < len(rows) <= 40 or any(r["result"] not in ("refused", "SURVIVED") for r in rows):
            raise RuntimeError("invalid or incomplete mutation run: "+unit)
        # Exhaustive historical reviews include sites outside a sample.
        selected = Counter(key(r) for r in rows)
        allowed &= selected
        if actual != allowed:
            raise RuntimeError((actual-allowed,allowed-actual))
        results[unit] = dict(seeded=len(rows), refused=len(rows)-sum(actual.values()),
                             equivalent=sum(actual.values()),**identity)
    ledger.write_text(json.dumps(results,indent=2)+"\n")
    return results


def main():
    if sys.argv[1:]==["once"]:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            trial(Path(tmp))
        return
    if sys.argv[1:] not in ([], ["build"], ["harvest"], ["generated"]):
        raise SystemExit("usage: ./check.sh [build|harvest|generated]")
    pin = compiler_guard.identity()
    if sys.argv[1:] not in (["build"], ["generated"]):
        subprocess.run([sys.executable,"-B","oracle/workspace.py"], cwd=root, check=True)
        audit_ref=work/"plan-reference"
        audit_ref.mkdir(exist_ok=True)
        assert metadata_tests.harvest(audit_ref,tree)==metadata_tests.vectors.read_text()
        assert cargo_rows_tests.harvest(audit_ref,tree)==cargo_rows_tests.vectors.read_text()
        assert fresh_tests.harvest(audit_ref,tree)==fresh_tests.vectors.read_text()
        assert plan_tests.harvest(audit_ref,tree)==plan_tests.vectors.read_text()
        assert walk_tests.harvest(work) == walk_tests.vectors.read_text()
        assert visit_tests.harvest(work) == visit_tests.vectors.read_text()
        assert directive_tests.harvest(work) == directive_tests.vectors.read_text()
        assert location_tests.harvest(work) == location_tests.vectors.read_text()
        assert configuration_tests.harvest(work) == configuration_tests.vectors.read_text()
        assert compile_tests.harvest(work) == compile_tests.vectors.read_text()
        assert wrapper_tests.harvest(audit_ref,tree) == wrapper_tests.vectors.read_text()
        assert resident_tests.harvest(work) == resident_tests.vectors.read_text()
        assert read_policy_tests.harvest(work) == read_policy_tests.vectors.read_text()
        assert chain_tests.harvest(work) == chain_tests.vectors.read_text()
        assert home_tests.harvest(work) == home_tests.vectors.read_text()
        assert watch_tests.harvest(work) == watch_tests.vectors.read_text()
        assert select_tests.harvest(work) == select_tests.vectors.read_text()
        assert destinations_tests.harvest(work) == destinations_tests.vectors.read_text()
        assert publisher_tests.harvest(work) == publisher_tests.vectors.read_text()
        assert host_build_tests.harvest(work) == host_build_tests.vectors.read_text()
        assert runtime_tests.harvest(work) == runtime_tests.vectors.read_text()
        assert handover_tests.harvest(work) == handover_tests.vectors.read_text()
        assert tier_tests.harvest(work) == tier_tests.vectors.read_text()
        assert hourly_tests.harvest(work) == hourly_tests.vectors.read_text()
        assert record_tests.harvest(work) == record_tests.vectors.read_text()
        assert normalize_tests.harvest(work) == normalize_tests.vectors.read_text()
        assert rule_tests.harvest(work) == rule_tests.vectors.read_text()
        assert audit_tests.harvest(work) == audit_tests.vectors.read_text()
        data, ref = rust(False)
        if sys.argv[1:]==["harvest"]:
            print(work/"at_catalogue_reference.jsonl")
            return
        assert data == vectors.read_bytes(), "original catalogue vectors changed"
    shutil.copyfile(root/"types.lsrk", work/"types.lsrk")
    stage_store(work)
    (work/"catalogue.lsrk").write_text(source())
    lib = build("catalogue.lsrk", ["--static-lib", "libcatalogue.a","--emit-abi", "abi"])
    if sys.argv[1:] != ["build"]:
        comparisons = audit_generated.compare(work)
        compiler_guard.verify(pin)
        if sys.argv[1:] == ["generated"]:
            record = dict(**pin, exact3_pin=env["EXACT3_PIN"], **comparisons)
            (work/"generated.json").write_text(json.dumps(record,indent=2)+"\n")
            return
    n = native(work)
    metadata=metadata_tests.replay(work/"metadata",env,True)
    cargo_rows=cargo_rows_tests.replay(work/"cargo_rows",env,True)
    fresh=fresh_tests.replay(work/"fresh",env,True)
    plans=plan_tests.replay(work/"plan",env,True)
    tests, _ = cases()
    (work/"catalogue_wasm.lsrk").write_text(source()+"\n"+tests.replace("pub fn test_", "@export_abi\npub fn test_"))
    wasm = build("catalogue_wasm.lsrk", ["--target=wasm32","--wasm-ld-arg=-zstack-size=262144","-o","catalogue.wasm"])
    subprocess.run(["node",root/"oracle/wasm.js",work/"catalogue.wasm",str(n)],check=True)
    compiler_guard.verify(pin)
    if sys.argv[1:]:
        return
    traces=watch_tests.linked_traces(work/"watch-traces",work/"abi/catalogue.rs",work/"libcatalogue.a")
    actual, adapter = rust(True)
    assert actual == data, "linked result does not match Rust"
    import store_overlay, store_controls
    controls = store_controls.probe(work,tree)
    store_tests_run = store_overlay.check()
    matrix = mutations()
    compiler_guard.verify(pin)
    results = dict(**pin, exact3_pin=env["EXACT3_PIN"],
                   scope="Non-Unix module compiled by path on the build host, plus Unix archive paths and Cargo flag helpers, digest, cache verification, lock path, entry names, eviction, machine cache resolution, file operations and complete cache lifecycle. No application build.",
                   library=lib, wasm=wasm, commands=[ref, adapter, native_report.command("catalogue_test.lsrk"),
                   f"node ../oracle/wasm.js catalogue.wasm {n}"], vectors=len(data.splitlines()),
                   sha256=hashlib.sha256(data).hexdigest(), native=n, wasm_passed=n, metadata_native=metadata,metadata_wasm=metadata,cargo_rows_native=cargo_rows,cargo_rows_wasm=cargo_rows,fresh_native=fresh, fresh_wasm=fresh, audit_plans_native=plans, audit_plans_wasm=plans,
                   audit_generated=comparisons, linked=len(actual.splitlines()), store_overlay=store_tests_run, store_controls=controls, watch_traces=traces, kmutate=matrix, rung3=False)
    Path("evidence.json").write_text(json.dumps(results,indent=2)+"\n")


if __name__=="__main__":
    main()
