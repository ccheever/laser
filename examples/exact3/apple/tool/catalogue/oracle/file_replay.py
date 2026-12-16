"""Run original case bodies in disposable stock and linked workspaces."""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
sys.path.insert(0,str(Path.cwd()/"oracle"))
from adapter import overlay
import compiler_guard
import input_overlay
import catalogue_bodies
root=Path(os.environ["RUST_TREE"])/"apple/tool"
work=overlay.work
mode=sys.argv[1]
assert mode in ("stock","linked")
folder=Path(sys.argv[2]).resolve()
pin=compiler_guard.identity()
manifest=Path(sys.argv[4]) if len(sys.argv)>4 else folder.parent/"joined-targets.json"
info=json.loads(manifest.read_text())
assert info["exact3_pin"]==os.environ["EXACT3_PIN"]
assert all(info[k]==v for k,v in pin.items()) and not info["failures"]
assert info["joined"]["sha256"]==hashlib.sha256((folder/"apple_join.lsrk").read_bytes()).hexdigest()
reports=Path(os.environ.get("AT_CATALOGUE_RESULTS",work))
base=reports/("replay-"+mode)
base.mkdir(exist_ok=True)
files={"tests":"src/build/catalogue_tests.rs","publication_tests":"src/build/catalogue_publication_tests.rs",
       "hourly":"tests/hourly_prebuild.rs","helper":"tests/hourly/mod.rs"}
data=dict(**pin,exact3_pin=info["exact3_pin"],mode=mode,graph=info["joined"]["sha256"] if mode=="linked" else None,
          files={name:hashlib.sha256((root/path).read_bytes()).hexdigest() for name,path in files.items()},cases={})



def attach_inputs():
    """Read sibling adapters unchanged. Keep its unrelated resolver out of this overlay."""
    directory=Path("catalogue_inputs/oracle/adapter")
    inputs=overlay.tool/"src/build/catalogue_inputs.rs"
    source=inputs.read_text()
    assert "at_catalogue_key(" in source
    def replace(before,after):
        nonlocal source
        assert source.count(before)==1,before
        source=source.replace(before,after)
    def splice(body):
        nonlocal source
        signature=re.match(r'(?:pub\(super\) )?fn (\w+)\(',body)
        name=signature[1]
        start=re.search(r'^(?:pub\(super\) )?fn '+name+r'\(',source,re.M).start()
        end=source.index('\n}',start)+2
        source=source[:start]+body+source[end:]
    for body in (directory/"inputs.rs").read_text().strip().split("\n\n"):
        if body.startswith(("fn declared_sources(","    pub(super) fn key(")):continue
        splice(body)
    source=source.replace("Sha256::","ci::Stream::")
    source=re.sub(r"(?<!fn )\bframe\(","ci::frame(",source)
    a=source.index("    let Some(config) =",source.index("fn config_bypass("))
    b=source.index('        if build\n            .get("rustc")',a)
    source=source[:a]+'''    if let Some(reason)=ci::reason(ci::config(bytes,release as u32)){return Some(reason)}
    let config=std::str::from_utf8(bytes).unwrap().parse::<toml::Table>().unwrap();
    let build=config.get("build").and_then(toml::Value::as_table);
    if let Some(build)=build {
'''+source[b:]
    replace('library_directories: BTreeMap<PathBuf, BTreeSet<PathBuf>>,','library_directories: Libraries,')
    replace('if after != self.library_directories[directory] {',
            'if Libraries::order(ix(self.library_directories.index(directory)),after,Some(self.library_directories.get(directory))).map_err(|e|e.to_string())?.is_none() {')
    replace('&self.snapshot.library_directories[directory]','self.snapshot.library_directories.get(directory)')
    replace('fn library_paths(directory: &Path) -> io::Result<BTreeSet<PathBuf>>',
            'fn library_paths(directory: &Path) -> io::Result<Vec<PathBuf>>')
    replace('let files = library_paths(directory)?;','let files=Libraries::order(0,library_paths(directory)?,None)?.unwrap();')
    replace('if after != self.files[file] {',
            'if !ci::at_catalogue_snapshot(&at_ci_observation(&self.files[file]),&at_ci_observation(&after)).unwrap() {')
    bridge=(directory/"bridge.rs").read_text()
    payload=(directory/"payload.rs").read_text()
    observations=(directory/"observe.rs").read_text()
    source+="\nmod ci { pub use crate::at_bridge::*;\n"+bridge[bridge.index("pub fn encode("):]+"}\n"
    source+=payload[payload.index("fn ix("):payload.index("fn range(")]
    source+=payload[payload.index("#[derive(Default)]\nstruct Libraries"):]
    source+=observations[:observations.index("// K owns the index")]
    inputs.write_text(source)

def prepare():
    subprocess.run([sys.executable,"-B","oracle/workspace.py"],check=True)
    (overlay.tree/"target").mkdir(exist_ok=True)
    if mode=="linked":
        shutil.copyfile(folder/"abi/apple_join.rs",folder/"abi/apple_tool.rs")
        os.environ["AT_WORK"]=str(folder)
        overlay.install(folder)
        kinds=re.search(r'"complete_module","([^"]+)"',Path("catalogue/oracle/audit_check.py").read_text())[1].split()
        input_overlay.install(overlay.tool,kinds,Path("catalogue/oracle/adapter").resolve(),probes=False)
        attach_inputs()
        data["catalogue_bodies"]=catalogue_bodies.verify(
            (root/"src/build/catalogue.rs").read_text(),
            (overlay.tool/"src/build/catalogue.rs").read_text())
    else:
        for p in (root/"src/build").glob("catalogue*.rs"):
            assert p.read_bytes()==(overlay.tool/"src/build"/p.name).read_bytes()
    for name,path in files.items():assert (root/path).read_bytes()==(overlay.tool/path).read_bytes()


def build(env,hourly):
    args=["--test","hourly_prebuild"] if hourly else ["--lib"]
    cmd=["cargo","test","--jobs","1","--offline","--locked","-p","exact-apple-tool",*args,"--no-run","--message-format=json-render-diagnostics"]
    with (base/("hourly-build.log" if hourly else "build.log")).open("w") as log:
        lines=subprocess.check_output(cmd,env=env,cwd=overlay.tree,stderr=log,text=True)
    target="hourly_prebuild" if hourly else "exact_apple_tool"
    path,=[r["executable"] for r in map(json.loads,lines.splitlines()) if r.get("executable") and r["profile"]["test"] and r["target"]["name"]==target]
    return path


def cases(group):
    text=(root/files[group]).read_text()
    names=re.findall(r'^#\[test\]\n((?:#\[.*\]\n)*)fn (\w+)\(',text,re.M)
    assert len(names)==text.count("#[test]"),(group,len(names))
    return [(name,"#[ignore" in attrs) for attrs,name in names]


def one(binary,group,name,ignored,env,suffix=""):
    case=name if group=="hourly" else "build::catalogue::"+group+"::"+name
    cmd=[binary,"--test-threads=1","--exact","--nocapture",*(["--ignored"] if ignored else []),case]
    output=base/(name+suffix+".log")
    with output.open("w") as log:
        code=subprocess.call(cmd,cwd=overlay.tool,env=env,stdout=log,stderr=subprocess.STDOUT)
    result=output.read_text(errors="replace")
    passed="1 passed; 0 failed" in result
    assert case in result and ((code==0 and passed) or (code==101 and "0 passed; 1 failed" in result)),(case,code,result[-400:])
    data["cases"][case+suffix]=dict(exit=code,ignored=ignored,group=group,toolchain=env.get("RUSTUP_TOOLCHAIN","workspace"))
    compiler_guard.verify(pin)
    (base/"results.json").write_text(json.dumps(data,indent=2)+"\n")
    print(group,name+suffix,code,flush=True)


def run():
    prepare()
    env=overlay.isolated()
    assert not any(k.startswith(("EXACT_TEST_","EXACT_HOURLY_")) for k in env)
    target=base/"target"
    private=base/"private-store"
    target.mkdir(exist_ok=True)
    env.update(EXACT_APPLE_CATALOGUE_CACHE=str(private),CARGO_NET_OFFLINE="true")
    binary=build(env,False)
    data["compiler"]=subprocess.check_output(["rustc","--version"],env=env,cwd=overlay.tool,text=True).strip()
    runtime=env.get("AT_CATALOGUE_DEVICE_TOOLCHAIN")
    device=dict(env,RUSTUP_TOOLCHAIN=runtime) if runtime else env
    data["device"]=subprocess.check_output(["rustc","--version"],env=device,cwd=overlay.tool,text=True).strip()
    for group in ["tests","publication_tests"]:
        for name,ignored in cases(group):
            if name=="capture_reuse_catalogue":continue
            sdk=name in ("catalogue_keys_select_the_changed_archive_inputs","catalogue_configuration_is_keyed_by_position_and_contents",
                         "catalogue_hashes_each_input_once_with_four_or_thirty_two_recipes","guarded_catalogue_publishes_with_an_outside_loader")
            overrides={}
            if name.startswith("guarded_"):
                overrides.update(CARGO_TARGET_DIR=str(target),EXACT_HOURLY_PRIVATE_TARGET=str(target),EXACT_HOURLY_NATIVE_CACHE="1")
            one(binary,group,name,ignored,dict(env,**overrides))
            if sdk and runtime:one(binary,group,name,ignored,dict(device,**overrides),"-device")
    hourly=build(env,True)
    one(hourly,"hourly","declared_reader_refuses_unpublished_compiler_inputs",True,env)
    print("Finished initial file replay",len(data["cases"]),flush=True)



def seed():
    """Give the linked publisher an independent copy of committed stock entries."""
    assert mode=="linked"
    source=reports/"replay-stock/publication-store"
    target=base/"publication-store"
    target.mkdir(exist_ok=True)
    copied={}
    def checksum(path):
        assert not path.is_symlink() and path.is_dir()
        digest=path/"sha256"
        archive=path/"archive.a"
        assert not digest.is_symlink() and not archive.is_symlink()
        key,expected=digest.read_text().splitlines()
        assert key==path.name and re.fullmatch("[0-9a-f]{64}",expected)
        hasher=hashlib.sha256()
        with archive.open("rb") as stream:
            for block in iter(lambda:stream.read(1024*1024),b""):
                hasher.update(block)
        assert hasher.hexdigest()==expected,path
        return expected
    for entry in sorted(source.iterdir()) if source.exists() else []:
        if not re.fullmatch("[0-9a-f]{64}",entry.name):continue
        expected=checksum(entry)
        dest=target/entry.name
        if not dest.exists():
            dest.mkdir()
            for name in ("archive.a","sha256"):
                shutil.copyfile(entry/name,dest/name)
        assert checksum(dest)==expected
        assert not (dest/"archive.a").samefile(entry/"archive.a")
        copied[entry.name]=expected
    compiler_guard.verify(pin)
    (base/"restoration-inputs.json").write_text(json.dumps(copied,indent=2)+"\n")
    print("Checked private archive copies",len(copied),flush=True)


def publications(stop_after=None):
    # Continue in the workspace that ran the case-by-case comparisons.
    # Leave all generated archives in an explicit private store.
    saved=json.loads((base/"results.json").read_text())
    for key in ("mode","graph","files","exact3_pin",*pin):
        assert saved[key]==data[key]
    data.update(saved)
    assert (work/".controls-workspace").is_file()
    for name,path in files.items():assert (root/path).read_bytes()==(overlay.tool/path).read_bytes()
    catalogue=(overlay.tool/"src/build/catalogue.rs").read_text()
    if mode=="linked":
        check=catalogue_bodies.verify((root/"src/build/catalogue.rs").read_text(),catalogue)
        if "catalogue_bodies" in data:assert data["catalogue_bodies"]==check
        data["catalogue_bodies"]=check
        os.environ["AT_WORK"]=str(folder)
    else:
        assert catalogue==(root/"src/build/catalogue.rs").read_text()
    env=overlay.isolated()
    assert not any(k.startswith(("EXACT_TEST_","EXACT_HOURLY_")) for k in env)
    binary=build(env,False)
    hourly=build(env,True)
    target=base/"target"
    store=base/"publication-store"
    env.update(EXACT_APPLE_CATALOGUE_CACHE=str(store),CARGO_NET_OFFLINE="true",CARGO_TARGET_DIR=str(target),
               EXACT_HOURLY_PRIVATE_TARGET=str(target),EXACT_HOURLY_NATIVE_CACHE="1")
    env["HOME"]=str(base/"publication-home")
    Path(env["HOME"]).mkdir(exist_ok=True)
    runtime=env.get("AT_CATALOGUE_DEVICE_TOOLCHAIN")
    device=dict(env,RUSTUP_TOOLCHAIN=runtime) if runtime else env
    def invoke(binary,group,name,env,suffix=""):
        qualified=name if group=="hourly" else "build::catalogue::"+group+"::"+name
        if qualified+suffix in data["cases"]:return
        print("Starting",name+suffix,flush=True)
        one(binary,group,name,True,env,suffix)
    for suffix,child in [("",env),*([("-device",device)] if runtime else [])]:
        probe=dict(child,EXACT_TEST_CATALOGUE_SNAPSHOT=str(store),EXACT_TEST_CATALOGUE_HASHES=str(base/("hashes"+suffix+".json")))
        invoke(binary,"tests","capture_reuse_catalogue",probe,suffix)
    if stop_after=="snapshots":return
    invoke(hourly,"hourly","resident_host",env)
    invoke(hourly,"hourly","device_catalogue",env)
    invoke(hourly,"hourly","simulator_catalogue",env)
    if stop_after=="simulator":return
    if runtime:invoke(hourly,"hourly","device_catalogue",device,"-device")
    for group in ["tests","publication_tests","hourly"]:
        for name,_ in cases(group):
            key=name if group=="hourly" else "build::catalogue::"+group+"::"+name
            assert key in data["cases"],key
    print("Completed file replay",len(data["cases"]),flush=True)


def helper():
    """Call both sides of the original bool forwarding helper in fresh processes."""
    saved=json.loads((base/"results.json").read_text())
    for key in ("mode","graph","files","exact3_pin",*pin):
        assert data[key]==saved[key]
    data.update(saved)
    assert (work/".controls-workspace").is_file()
    for path in files.values():
        assert (root/path).read_bytes()==(overlay.tool/path).read_bytes()
    module=(overlay.tool/"src/build/catalogue.rs").read_text()
    assert ("at_catalogue_handoff(" in module)==(mode=="linked")
    if mode=="linked":os.environ["AT_WORK"]=str(folder)
    env=overlay.isolated()
    example=overlay.tool/"examples/at_hourly_helper.rs"
    source='''#[path="../tests/hourly/mod.rs"]
mod hourly;
fn main() {
    let simulator = std::env::args().nth(1).unwrap() == "simulator";
    match hourly::catalogue(simulator) {
        Ok(()) => println!("ok"),
        Err(e) => println!("{e}"),
    }
}
'''
    assert not example.exists() or example.read_text()==source
    example.write_text(source)
    cmd=["cargo","build","--jobs","1","--offline","--locked","-p","exact-apple-tool",
         "--example","at_hourly_helper","--message-format=json-render-diagnostics"]
    with (base/"helper-build.log").open("w") as log:
        lines=subprocess.check_output(cmd,env=env,cwd=overlay.tree,stderr=log,text=True)
    binary,=[r["executable"] for r in map(json.loads,lines.splitlines()) if r.get("executable")
             and r["target"]["name"]=="at_hourly_helper"]
    path=base/"helper"
    products=path/"row/products"
    products.mkdir(exist_ok=True,parents=True)
    outputs={}
    for name in ("device","simulator"):
        publication=path/("prebuilt-apple-"+name)
        publication.mkdir(exist_ok=True)
        (publication/"stamp").write_text("private")
        for admit in (True,False):
            resource="cache:apple-"+name
            isolated=dict(env,EXACT_HOURLY_PRODUCTS=str(products),EXACT_HOURLY_PUBLISHES="other",
                          EXACT_HOURLY_PREBUILT=resource if admit else "",EXACT_APPLE_CATALOGUE_CACHE=str(path/"store"))
            text=subprocess.check_output([binary,name],env=isolated,cwd=overlay.tool,text=True).strip()
            if admit:assert text=="ok",text
            else:assert name+" catalogue reader has no "+resource+" prerequisite" in text,text
            outputs[name+("-private" if admit else "-refused")]=text
    compiler_guard.verify(pin)
    data["helper"]=outputs
    (base/"results.json").write_text(json.dumps(data,indent=2)+"\n")
    print(outputs,flush=True)

def failures(out,report):
    # Match original test panic locations, stable causes and platform errors.
    # Do not compare job numbers, paths, transient timings or generated filenames.
    reasons={}
    for key,row in report["cases"].items():
        if row["exit"]==0:continue
        log=(out/(key.split("::")[-1]+".log")).read_text(errors="replace")
        locations=re.findall(r'panicked at (apple/tool/(?:src|tests)/[^:]+:\d+:\d+):',log)
        if "read Rust libraries for aarch64-apple-ios" in log and "No such file or directory" in log:
            reason="aarch64-apple-ios library directory absent"
        elif "error[E0463]" in log and "can't find crate for " in log and "aarch64-apple-ios" in log:
            reason="aarch64-apple-ios E0463"
        elif "changed target library bytes retained the archive key" in log:
            reason="target key unchanged after replacement"
        elif ('left: "'+"a"*64+'"' in log and 'right: "private"' in log):
            reason="keyed stamp persisted for unkeyed environment read"
        else:
            raise AssertionError(("unclassified failure",key,log[-600:]))
        assert row["ignored"],key
        reasons[key]=dict(reason=reason,locations=locations)
    return reasons

def compare():
    left,right=[json.loads((reports/("replay-"+key)/"results.json").read_bytes()) for key in ("stock","linked")]
    for report in [left,right]:
        for key in ("files","exact3_pin",*pin):assert data[key]==report[key]
    assert left["mode"]=="stock" and left["graph"] is None and right["mode"]=="linked"
    assert right["graph"]==info["joined"]["sha256"]
    assert right["catalogue_bodies"]["original"]==61
    assert left["compiler"]==right["compiler"] and left["device"]==right["device"]
    assert left["helper"]==right["helper"] and len(left["helper"])==4
    assert set(left["cases"])==set(right["cases"])
    expected=set()
    for group in ("tests","publication_tests","hourly"):
        for name,ignored in cases(group):
            key=name if group=="hourly" else "build::catalogue::"+group+"::"+name
            expected.add(key)
            assert left["cases"][key]["ignored"]==ignored
    assert expected<=set(left["cases"])
    for key,row in left["cases"].items():
        if not key.endswith("-device"):
            assert key in expected,key
            continue
        assert key[:-7] in expected and row["ignored"],key
    diff={name:(left["cases"][name],right["cases"][name]) for name in left["cases"]
          if left["cases"][name]!=right["cases"][name]}
    print("Case differences",diff,flush=True)
    assert not diff
    causes=failures(reports/"replay-stock",left)
    assert causes==failures(reports/"replay-linked",right)
    archives={}
    for suffix in ("","-device"):
        case="build::catalogue::tests::capture_reuse_catalogue"+suffix
        if case not in left["cases"] or left["cases"][case]["exit"]:continue
        stock,linked=[json.loads((reports/("replay-"+provider)/("hashes"+suffix+".json")).read_bytes())
                      for provider in ("stock","linked")]
        assert stock==linked and len(stock)==7
        assert all(re.fullmatch("[0-9a-f]{64}",v) for v in stock.values())
        archives[case]=stock
    results={"archives":archives,"causes":causes,"stock":left,"linked":right,"tests":len(expected),"invocations":len(right["cases"]),
             "failed_cases":[key for key,row in right["cases"].items() if row["exit"]]}
    seeds=reports/"replay-linked/restoration-inputs.json"
    results["private_archive_inputs"]=json.loads(seeds.read_bytes())
    compiler_guard.verify(pin)
    (reports/"catalogue-cases.json").write_text(json.dumps(results,indent=2)+"\n")
    print(results["tests"],results["invocations"],results["failed_cases"],flush=True)


if __name__=="__main__":
    {"initial":run,"seed":seed,"snapshots":lambda:publications("snapshots"),
     "simulator":lambda:publications("simulator"),"publications":publications,"helper":helper,"compare":compare}[sys.argv[3] if len(sys.argv)>3 else "initial"]()
