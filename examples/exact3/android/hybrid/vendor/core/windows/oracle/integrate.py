"""Replace only app.rs in a disposable tree. Preserve all tests and fixtures."""
from pathlib import Path
import hashlib
import os
import re
import shutil
import subprocess

base = Path("oracle/adapter")
package = "engine/core-engine"

def observed(source):
    # Instrument the generated bindings after both the native call and
    # its status check. A memoized or stock answer emits no such event.
    def add(match):
        code,name=match.group(0),match.group(1)
        assert 'unsafe {' in code and 'LaserError::from_status(st)?' in code
        return code.replace('    Ok(out_ret)', f'''    static OBSERVED: std::sync::Once = std::sync::Once::new();
    OBSERVED.call_once(|| eprintln!("CE_RETURN[{name}]"));
    Ok(out_ret)''')
    result,n=re.subn(r'^pub fn ((?:ce_\w+|route_run))\([^\n]+\{\n.*?^    Ok\(out_ret\)',add,source,flags=re.M|re.S)
    assert n>0 and result.count('CE_RETURN[')==n
    return result

def require_calls(result):
    for stream in ('calls','reference_calls'):
        required=set(Path('oracle/'+stream+'.txt').read_text().split())
        assert required and not (required-set(result[stream])), (stream,sorted(required-set(result[stream])))

def overlay(tmp, tree, abi):
    root=tmp/"integration"
    if root.exists():
        shutil.rmtree(root)
    shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns(".git","target",".lake"))
    engine=root/package
    lib=engine/"ce-windows"
    lib.mkdir()
    # Separate Cargo artifacts for different linked K programs and adapters.
    digest=hashlib.sha256()
    for path in [abi/"libwindows.a",abi/"libroute_k.a",abi/"windows.rs",abi/"route.rs",
                 Path("effects.lsrk"),Path(__file__),*sorted(base.glob("*.rs"))]:
        digest.update(path.read_bytes())
    version="0.1.0-k"+digest.hexdigest()[:16]
    (lib/"Cargo.toml").write_text(f"""[package]
name = "ce-windows"
version = "{version}"
edition = "2021"
[lib]
path = "lib.rs"
[dependencies]
serde_json = "1"
""")
    for name in ["windows.rs","route.rs"]:
        (lib/name).write_text(observed((abi/name).read_text()))
    (lib/"lib.rs").write_text('include!("windows.rs");\npub mod route { include!("route.rs"); }\npub use serde_json;\n')
    ops=re.findall(r"^const CE_WINDOWS_OP_(\w+): u32=(\d+)$",Path("effects.lsrk").read_text(),re.M)
    assert len(ops)==len({value for name,value in ops}) and ops
    constants="".join(f"pub const {name}: u32={value};\n" for name,value in ops)
    with (lib/"lib.rs").open("a") as stream:
        schema=re.search(r"^const CE_NAV_SNAPSHOT_SCHEMA: u32=(\d+)$",Path("snapshot.lsrk").read_text(),re.M)
        stream.write(f"pub const NAV_SNAPSHOT_SCHEMA: u32={schema[1]};\n")
        stream.write("pub mod operation {\n"+constants+"}\n")
    os.environ["CE_WINDOWS_ABI"]=str(abi)
    (lib/"build.rs").write_text("""fn main(){
    let dir=std::env::var("CE_WINDOWS_ABI").unwrap();
    println!("cargo:rerun-if-env-changed=CE_WINDOWS_ABI");
    println!("cargo:rustc-link-search=native={dir}");
    for name in ["windows","route_k"] {
        println!("cargo:rerun-if-changed={dir}/lib{name}.a");
        println!("cargo:rustc-link-lib=static={name}");
    }
}
""")
    manifest=engine/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]",'[dependencies]\nce-windows = { path = "ce-windows" }'))
    lock=root/"Cargo.lock"
    text=lock.read_text()
    offset=text.index("dependencies = [",text.index('name = "exact-core-engine"'))+len("dependencies = [")
    lock.write_text(text[:offset]+'\n "ce-windows",'+text[offset:]+
                    f'\n[[package]]\nname = "ce-windows"\nversion = "{version}"\ndependencies = [\n "serde_json",\n]\n')
    (engine/"src/app").mkdir(exist_ok=True)
    for file in base.glob("*.rs"):
        if file.name!="app.rs":
            shutil.copyfile(file,engine/"src/app"/file.name)
    body=(base/"app.rs").read_text().replace('include!("','include!("app/')
    (engine/"src/app.rs").write_text(body)
    for path in (tree/package/"tests").rglob("*"):
        if path.is_file():
            assert path.read_bytes()==(root/path.relative_to(tree)).read_bytes()
    return root

def diagnosis(data):
    failures = re.findall(r'^test (.+?) \.\.\. FAILED$',data,re.M)
    if not failures:
        return data[data.find("error"):][-1700:]
    reasons = re.findall(r"^called .+|^assertion .+",data,re.M)
    return "\n".join(["FAILED "+name for name in failures]+list(dict.fromkeys(reasons)))

def cargo(tmp, root, label, *options):
    args=["cargo","test","--offline","--locked",*options]
    log=tmp/(label+".log")
    print(" ".join(args),flush=True)
    with log.open("w") as stream:
        proc=subprocess.run(args,cwd=root,stdout=stream,stderr=subprocess.STDOUT)
    data=log.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',data)
    result=dict(command=" ".join(args),exit=proc.returncode,
                **{k:sum(int(c[i]) for c in counts) for i,k in enumerate(["passed","failed","ignored"])})
    if proc.returncode:
        result["diagnostic"]=diagnosis(data)
    print(result,flush=True)
    return result

def verify(tmp,tree,abi):
    root=overlay(tmp,tree,abi)
    engine=['-p','exact-core-engine']
    tests={}
    import harvest
    probe=tmp/"diagnose"
    probe.mkdir(exist_ok=True)
    cases=root/package/"tests/multi_window_1212.rs"
    path=root/package/"src/app.rs"
    original=path.read_bytes()
    try:
        path.write_bytes((tree/package/"src/app.rs").read_bytes())
        answers,negative=harvest.from_cargo(probe,root,cases)
        assert answers==Path("oracle/vectors.tsv").read_text()
        assert not negative['calls'] and not negative['reference_calls']
        try:
            require_calls(negative)
        except AssertionError:
            print("Refused stock app.rs despite matching records",flush=True)
        else:
            raise AssertionError("accepted adapter bypass")
        tests["stock_bypass"]=dict(**negative,records=len(answers.splitlines()),refused=True)
    finally:
        path.write_bytes(original)
    import segmented
    tests['segmented']=segmented.verify(probe,root)
    values,tests["assigned"]=harvest.from_cargo(probe,root,cases)
    require_calls(tests["assigned"])
    (probe/"adapter.tsv").write_text(values)
    assert values==Path("oracle/vectors.tsv").read_text()
    tests["adapter_records"]=len(values.splitlines())
    tests['dependent']=cargo(tmp,root,'worker','-p','exact-engine-worker')
    assert tests['dependent']['exit']==0 and tests['dependent']['passed']>0
    tests['crate']=cargo(tmp,root,'all',*engine)
    if tests['crate']['exit']:
        check_fixture(tests['crate'])
        targets=sorted(f.stem for f in (root/package/'tests').glob('*.rs') if f.stem!='contract')
        others=[a for name in targets for a in ['--test',name]]
        tests['other_targets']=cargo(tmp,root,'remaining',*engine,'--lib',*others,'--no-fail-fast')
        tests['doc']=cargo(tmp,root,'docs',*engine,'--doc')
    tests['passed']=tests['crate']['exit']==0
    return tests

def check_fixture(result):
    message=result.get("diagnostic","")
    assert 'error[E0063]: missing field `clipboard` in initializer of `Links`' in message
    assert 'core-link/tests/fixtures/body.expr:1:1' in message
    assert re.findall(r'error\[E\d+\]',message)==['error[E0063]']
