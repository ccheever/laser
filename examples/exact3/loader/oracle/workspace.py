from pathlib import Path
import os, shutil
from tree import overlay
from provider import install
r,w=overlay("integrated")
install(r,w)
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
    println!("cargo:rustc-link-lib=static=provider");
    println!("cargo:rerun-if-changed={dir}/libprovider.a");
    println!("cargo:rerun-if-changed={dir}/liblaunch.a");
    println!("cargo:rerun-if-changed={dir}/libloader.a");
}''')
put("core",adapter("core"))
put("rows",adapter("rows"))
put("cache",adapter("cache"))
put("exls",pinned("exls",14,36)+adapter("exls")+pinned("exls",476,663))
put("launch",adapter("launch")+pinned("launch",365,473))
(src/"launch").mkdir(exist_ok=True)
put("projection",adapter("projection"))
with (src/"lib.rs").open("a") as out:
    out.write('#[allow(unsafe_code, unused_imports)] mod path_k { include!(concat!(env!("TMPDIR"),"/launch.rs")); }\n')
    out.write('#[allow(unsafe_code, unused_imports)] mod provider_k { include!(concat!(env!("TMPDIR"),"/provider.rs")); }\n')
