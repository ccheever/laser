import json
import os
import re
import shutil


def link(tree, work):
    with (tree / "metal/build.rs").open("r+") as f:
        src = f.read()
        f.seek(0)
        f.write(src.replace('fn main() {', '''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("GM_WORK"));
    println!("cargo:rustc-link-lib=static=gm_sampling");
    println!("cargo:rerun-if-changed={}/libgm_sampling.a", env!("GM_WORK"));'''))


def benchmark(s, tree, cargo, run, add_module):
    add_module(tree, "gm_bench", "oracle/bench.rs")
    shutil.copyfile("oracle/ticks.tsv", s / "ticks.tsv")
    link(tree, s)
    build = run(cargo(tree, "--lib", "--release", "--no-run", "--message-format=json"), "bench-build.log")
    exe = next(obj["executable"] for obj in map(json.loads, (l for l in build.splitlines() if l.startswith("{")))
               if obj.get("executable") and obj["target"]["name"] == "exact_gpu_metal")
    print("pair,language,calls,checksum,elapsed_ns,peak_rss_bytes")
    ref = None
    for pair in range(8):
        for lang in (["K","Rust"] if pair%2 else ["Rust","K"]):
            import subprocess
            with open(s / "sample.log","w+") as sample:
                p = subprocess.Popen([exe,"--exact","gm_bench::paired_ticks","--nocapture"],
                                     stdout=sample,stderr=subprocess.STDOUT,env={**os.environ,"GM_LANG":lang})
                _, status, usage = os.wait4(p.pid,0)
                p.returncode = os.waitstatus_to_exitcode(status)
                sample.seek(0)
                log = sample.read()
                assert not p.returncode,log
                n,checksum,ns = re.search(r"sample (\d+) (\d+) (\d+)", log).groups()
            if ref is None:
                ref = n,checksum
            assert ref == (n,checksum)
            if pair:
                print(pair,lang,n,checksum,ns,usage.ru_maxrss,sep=",")
