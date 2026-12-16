from pathlib import Path
import os, re, shutil, subprocess, sys, json

def cases(tree):
    names=[]
    for p in ['tests.rs','tests/conflicts.rs','tests/file_cache.rs','tests/format.rs']:
        source=(tree/'loop/src/checks'/p).read_text()
        prefix="checks::tests::"+(Path(p).stem+"::" if "/" in p else "")
        names.extend(prefix+n for n in re.findall(r"^#\[test\]\n(?:#\[.*?\]\n)*fn (\w+)\(",source,re.M))
    if sys.platform!='linux':
        names=[n for n in names if not n.endswith('a_thread_the_machine_refuses_leaves_its_files_to_the_calling_thread')]
    return names

def isolated(name, output, returncode):
    cmd=["--exact",name,"--test-threads=1"]
    return dict(command=" ".join(["original-test-binary"]+cmd),exit=returncode,output=output)

def execute(dest, work, tree, kind):
    names=cases(tree)
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--lib','--','--exact','--include-ignored','--test-threads=1']+names
    log=work/(kind+'.log')
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG="0")
    if kind!="adapter":
        env["CARGO_TARGET_DIR"]=str(work/"stock-target")
    with log.open("w") as f:
        proc=subprocess.run(cmd,cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text()
    print(kind,text[-600:],flush=True)
    binary=dest/re.search(r'Running unittests src/lib.rs \((.+)\)',text)[1]
    listing=subprocess.check_output([binary,"--list"],cwd=dest,text=True)
    assert "checks::harvest" not in listing
    assert ("checks::k_contract:" in listing)==(kind=="adapter")
    passed=re.findall(r'^test (checks::\S+) .*? ok$',text,re.M)
    failed=re.findall(r'^test (checks::\S+) .*? FAILED$',text,re.M)
    assert set(names)==set(passed+failed) and bool(proc.returncode)==bool(failed), (set(names)-set(passed+failed),text[-900:])
    result=dict(command=' '.join(cmd),passed=len(passed),failed=failed,output=text[text.find('failures:'):] if failed else '')
    # Resource-constrained formatter cases spawn an isolated process under
    # FIXTURE_WAIT. Preserve the suite verdict even when the rerun passes.
    for name in failed:
        if name.startswith("checks::tests::format::"):
            r=subprocess.run([binary,"--exact",name,"--test-threads=1"],cwd=dest,env=env,
                stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            result.setdefault("isolated",[]).append(isolated(name,r.stdout,r.returncode))
    return result

def adapt(dest,work,tree,d):
    from adapter.install import install
    entries=install(tree,dest,d)
    shutil.copy(d/"libchecks.a",work/"libchecks.a")
    build=dest/"loop/build.rs"
    original=(tree/"loop/build.rs").read_text()
    build.write_text(original.replace("fn main() {", 'fn main() {\n    println!("cargo:rustc-link-search=native={}",std::env::var("CHECKS_LIB").unwrap());'))
    os.environ["CHECKS_LIB"]=str(work)
    os.environ["LIBRARY_PATH"]=os.pathsep.join([str(work),os.environ.get("LIBRARY_PATH","")]).rstrip(os.pathsep)
    result=execute(dest,work,tree,"adapter")
    (work/"adapter-run.json").write_text(json.dumps(result))
    return controls(dest,work,result,entries)

def controls(dest,work,result,entries):
    text=(work/"adapter.log").read_text()
    binary=dest/re.search(r'Running unittests src/lib.rs \((.+)\)',text)[1]
    cmd=[binary,"--exact","checks::k_contract"]
    def probe(bypass):
        return subprocess.run(cmd,cwd=dest,env=dict(os.environ,LOOP_CHECKS_BYPASS=bypass),
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    control=probe("")
    assert control.returncode==0 and "1 passed" in control.stdout,control.stdout
    rejected=[]
    for name in entries:
        r=probe(name)
        assert r.returncode and "checks::k_contract ... FAILED" in r.stdout, (name,r.stdout)
        rejected.append(name)
    witnesses={}
    for bypass,case in [
        ("substitutes","seeded_new_package_substitute_in_runtime_is_refused"),
        ("unowned","unowned_directory_names_its_missing_row_and_an_owned_directory_passes"),
        ("marker","conflicts::seeded_non_rust_files_cannot_hide_added_conflicts"),
        ("scope","file_cache::warm_scope_reuses_all_results_without_writing"),
        ("find","file_cache::warm_scope_reuses_all_results_without_writing"),
        ("inspect","nul_cannot_hide_text_and_binary_skips_are_counted"),
    ]:
        name="checks::tests::"+case
        assert name not in result["failed"]
        cmd[-1]=name
        r=probe(bypass)
        assert r.returncode and name in r.stdout and "1 failed" in r.stdout, (bypass,r.stdout[-500:])
        witnesses[bypass]=name
    result.update(original_refusals=witnesses,contract=1,refused=rejected,entries=len(entries))
    return result
