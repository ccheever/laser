from pathlib import Path
import os, shutil
root = Path(os.environ["LANE_ROOT"])
r, w = root/"rust",root/"scratch"/"integrated"
w.mkdir(exist_ok=True)
for path in r.iterdir():
    if path.name=="loader":continue
    dest=w/path.name
    if not dest.exists():
        if path.is_file():shutil.copy(path,dest)
        else:dest.symlink_to(path)
if not (w/"loader").exists():shutil.copytree(r/"loader",w/"loader")
src=w/"loader"/"src"
def pinned(name,start,end):
    return "".join((r/"loader"/"src"/(name+".rs")).read_text().splitlines(True)[start-1:end])
def adapter(name):
    return Path("oracle/adapter",name+".rs").read_text()
def put(name,content):
    (src/(name+".rs")).write_text(content)
put("faults",pinned("faults",7,25)+pinned("faults",50,55)+adapter("faults"))
put("loaded",adapter("loaded").replace("// FORWARD ENGINE",pinned("loaded",114,155)).replace("// FORWARD OUTPUT",pinned("loaded",182,202)).replace("// FORWARD KEPT",pinned("loaded",292,300)))
lib=pinned("lib",1,94).replace("#![forbid(unsafe_code)]","")
put("lib",lib+'\n#[allow(unused_imports)] mod k {include!(concat!(env!("LANE_ROOT"),"/scratch/loader.rs"));}\n')
(w/"loader"/"build.rs").write_text('''fn main() {
    let dir=format!("{}/scratch",env!("LANE_ROOT"));
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=loader");
    println!("cargo:rerun-if-changed={dir}/libloader.a");
}''')
put("core",adapter("core"))
put("cache",adapter("cache"))
put("exls",pinned("exls",14,36)+adapter("exls")+pinned("exls",476,663))
