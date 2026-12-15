from pathlib import Path
import os, shutil
d, rust = Path(os.environ["TMPDIR"]), Path(os.environ["RUST_TREE"])
r, w = rust,d/"integrated"
w.mkdir(exist_ok=True)
for path in r.iterdir():
    if path.name=="loader":continue
    dest=w/path.name
    if not dest.exists():
        if path.is_file():shutil.copy(path,dest)
        else:dest.symlink_to(path)
shutil.copytree(r/"loader",w/"loader",dirs_exist_ok=True)
src=w/"loader"/"src"
def pinned(name,start,end):
    return "".join((r/"loader"/"src"/(name+".rs")).read_text().splitlines(True)[start-1:end])
def adapter(name):
    return Path("oracle/adapter",name+".rs").read_text()
def put(name,content):
    (src/(name+".rs")).write_text(content)
put("faults",pinned("faults",7,25)+pinned("faults",50,55)+adapter("faults"))
put("loaded",adapter("loaded"))
lib=pinned("lib",1,40).replace("forbid(unsafe_code)","deny(unsafe_code)")+adapter("lib")+pinned("lib",85,94)
put("lib",lib+'\n#[allow(unsafe_code, unused_imports)] mod k {include!(concat!(env!("TMPDIR"),"/loader.rs"));}\n')
(w/"loader"/"build.rs").write_text('''fn main() {
    let dir=env!("TMPDIR");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=loader");
    println!("cargo:rustc-link-lib=static=launch");
    println!("cargo:rerun-if-changed={dir}/liblaunch.a");
    println!("cargo:rerun-if-changed={dir}/libloader.a");
}''')
put("core",adapter("core"))
put("cache",adapter("cache"))
put("exls",pinned("exls",14,36)+adapter("exls")+pinned("exls",476,663))
put("launch",adapter("launch")+pinned("launch",365,473))
(src/"launch").mkdir(exist_ok=True)
shutil.copy("oracle/adapter/projection.rs",src/"launch")
with (src/"lib.rs").open("a") as out:
    out.write('#[allow(unsafe_code, unused_imports)] mod path_k { include!(concat!(env!("TMPDIR"),"/launch.rs")); }\n')
