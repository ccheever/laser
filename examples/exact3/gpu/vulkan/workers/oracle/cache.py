import os,shutil,json
from pathlib import Path

def cache(s,run,bridge,oracle):
    folder=s/"cache-reference"
    if folder.exists():shutil.rmtree(folder)
    shutil.copytree(Path(os.environ["RUST_TREE"])/"gpu",folder,ignore=shutil.ignore_patterns(".git","target"))
    crate=folder/"vulkan"
    toml=crate/"Cargo.toml"
    toml.write_text(toml.read_text().replace("[dev-dependencies]\n",'[dev-dependencies]\nexact-gpu-manifest = { path = "../manifest" }\n'))
    src=(crate/"src/cache.rs").read_text()
    footer=src[src.index("#[cfg(test)]\n#[path"):]
    report=src[src.index("#[derive(Clone, Debug"):src.index("impl PipelineCacheReport")]
    reader="""
pub(super) fn check_reader(data:&[u8],n:u64,limit:u64)->Result<Vec<u8>,String>{
    read_within(data,n,limit)
}
"""
    (crate/"src/cache.rs").write_text(src+"\n"+reader)
    (crate/"src/worker_cache.rs").write_text((oracle/"cache_adapter.in").read_text()+"\n"+report+footer+"\n"+reader)
    shutil.copyfile(oracle/"cache_harvest.rs",crate/"tests/gv_cache.rs")
    args=["cargo","rustc","--offline","--locked","--release","--manifest-path",folder/"Cargo.toml",
          "-p","exact-gpu-vulkan","--test","gv_cache","--message-format=json","--","--extern",f"worker_bridge={bridge}"]
    log=run(args,"cache-build.log")
    for line in log.splitlines():
        if line.startswith("{"):
            entry=json.loads(line)
            if entry.get("executable") and entry.get("target",{}).get("name")=="gv_cache":
                binary=entry["executable"]
    output=run([binary,"--test-threads=1","--nocapture"],"cache-tests.log",
               env={**os.environ,"GV_CACHE":str(s/"cache-vectors")})
    assert "test cache_generated ... cache pairs 1000000" in output
    return output
