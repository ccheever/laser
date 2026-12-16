import os,shutil,json,re
from pathlib import Path

def cache(s,run,bridge,oracle,skip,bench=False):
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
pub(super) fn check_io(file:impl std::io::Read,limit:u64)->Result<Vec<u8>,String>{
    read_within(file,0,limit)
}
"""
    (crate/"src/cache.rs").write_text(src+"\n"+reader)
    (crate/"src/worker_cache.rs").write_text((oracle/"adapter/cache.in").read_text()+"\n"+report+footer+"\n"+reader)
    shutil.copyfile(oracle/"cache_harvest.rs",crate/"tests/gv_cache.rs")
    with (crate/"tests/gv_cache.rs").open("a") as f:
        f.write((oracle/"launch_harvest.rs").read_text())
        if bench:
            f.write((oracle/"bench.rs").read_text())
    with (crate/"src/resources/warm.rs").open("a") as f:
        f.write("\npub(super) fn reference_words(f:bool)->Vec<u32>{warming_words(f)}\n")
    shutil.copyfile(oracle/"pipeline_harvest.rs",crate/"tests/gv_pipeline.rs")
    with (crate/"src/ffi/pipelines.rs").open("a") as f:
        f.write("""
#[cfg(test)]
impl Compiler {
    pub(super) fn reference_counts(&self)->[u64;4]{
        [self.lost.load(Ordering::Acquire) as u64,self.warmed.load(Ordering::Acquire),
          self.live[0].load(Ordering::Acquire) as u64,self.live[1].load(Ordering::Acquire) as u64]
    }
}
""")
        f.write((oracle/"meter.in").read_text())
    with (crate/"tests/gv_pipeline.rs").open("a") as f:
        f.write((oracle/"meter.rs").read_text())
    for name in ("warm","pipelines"):
        shutil.copyfile(oracle/f"adapter/{name}.rs",crate/f"src/worker_{name}.rs")
    with (crate/"src/worker_warm.rs").open("a") as f:
        f.write("\npub(super) fn reference_words(f:bool)->Vec<u32>{warming_words(f)}\n")
    with (crate/"src/worker_pipelines.rs").open("a") as f:
        f.write("\nimpl Compiler {pub(super) fn reference_counts(&self)->[u64;4]{self.lock().totals}}\n")
    warm=(oracle/"launch_harvest.rs").read_text().replace("src/resources/warm.rs","src/worker_warm.rs")
    (crate/"tests/gv_hot.rs").write_text("use ash::vk; use std::io::Write;\n"+warm)
    pipe=(oracle/"pipeline_harvest.rs").read_text().replace("src/ffi/pipelines.rs","src/worker_pipelines.rs")
    (crate/"tests/gv_hotpipe.rs").write_text(pipe)
    for name in ("gv_pipeline","gv_hotpipe"):
        with (crate/f"tests/{name}.rs").open("a") as f:
            f.write((oracle/"concurrent.rs").read_text())
            if name=="gv_hotpipe":
                f.write((oracle/"queued.rs").read_text())
                f.write((oracle/"growth.in").read_text())
    from registration import compare, libraries
    def test_binary(name):
        args=["cargo","rustc","--offline","--locked","--release","--manifest-path",folder/"Cargo.toml",
              "-p","exact-gpu-vulkan","--test",name,"--message-format=json",
              "--","--extern",f"worker_bridge={bridge}"]
        if name in ("gv_pipeline","gv_hotpipe"):
            args.extend(["--cfg",'feature="corpus"'])
        log=run(args,name+"-build.log")
        for line in log.splitlines():
            if line.startswith("{"):
                entry=json.loads(line)
                if entry.get("executable") and entry.get("target",{}).get("name")==name:
                    return entry["executable"]
        raise RuntimeError("no test binary "+name)

    binary=test_binary("gv_cache")
    if not bench:
        widths=compare(s,run,bridge,crate,libraries(s,(s/"gv_cache-build.log").read_text()))
    if bench:
        samples=[]
        for i in range(7):
            pair={}
            for arm in (("rust","k") if i%2==0 else ("k","rust")):
                out=run([binary,"--exact","envelope_bench","--nocapture"],"bench-"+arm+".log",
                        env={**os.environ,"GV_BENCH":arm})
                ns,kib=map(int,re.search(r"envelope (\d+) (\d+)",out).groups())
                pair[arm]=dict(elapsed_ns=ns,process_peak_kib=kib or None)
            samples.append(pair)
            print(json.dumps(pair),flush=True)
        return samples
    output=run([binary,"--test-threads=1","--nocapture"],"cache-tests.log",
               env={**os.environ,"GV_CASES":"1000000","GV_LAUNCH":str(s/"launch-vectors"),"GV_CACHE":str(s/"cache-vectors")})
    pairs,reads=map(int,re.search(r"cache pairs (\d+) reads (\d+)",output).groups())
    faults=int(re.search(r"reader faults (\d+)",output)[1])
    assert min(pairs,reads)>=1_000_000 and faults>=78 and "test launch_capture ... ok" in output
    stats=dict(generated_pairs=pairs,generated_reads=reads,reader_faults=faults,
               registration_profiles=widths,cache_and_launch_tests=int(re.search(r"test result: ok\. (\d+) passed",output)[1]))
    wide=output.count("test cache_wide_length ... ok")
    assert wide==1, "cache_wide_length did not run"
    stats["cache_wide_length"]=wide
    captures=[]
    for op in ("room","warm","seal","open","message","read"):
        skip(binary,"cache_capture","gv_cache_"+op,"GV_CACHE")
    for op in ("gv_launch_step","gv_warming_words","gv_warming_job"):
        skip(binary,"launch_capture",op,"GV_LAUNCH")
    pipeline=test_binary("gv_pipeline")
    report=run([pipeline,"--test-threads=1","--nocapture"],"pipeline-tests.log",
               env={**os.environ,"GV_PIPELINE":str(s/"pipeline-vectors"),"GV_METER":str(s/"meter-vectors")})
    assert "test pipeline_capture ... ok" in report
    assert "test meter_capture ... ok" in report and "test compiler_overlap ... ok" in report
    for case in ("pipeline_capture","meter_capture"):
        stats[case]=report.count("test "+case+" ... ok")
    overlap=[report.count("test compiler_overlap ... ok")]
    skip(pipeline,"pipeline_capture","gv_pipeline_step","GV_PIPELINE")
    for test,kind in [("gv_hot","launch"),("gv_hotpipe","pipeline")]:
        app=test_binary(test)
        out=run([app,"--test-threads=1","--nocapture"],test+".log",
                env={**os.environ,"GV_"+kind.upper():str(s/(kind+"-adapter"))})
        if kind=="pipeline":
            assert "test compiler_overlap ... ok" in out
            overlap.append(out.count("test compiler_overlap ... ok"))
            stats["queue_thread_handoff"]=out.count("test queued_across_threads ... ok")
            assert stats["queue_thread_handoff"]>0
            stats["outstanding_products"]=int(re.search(r"outstanding products (\d+)",out)[1])
            assert stats["outstanding_products"]>1024
        assert "test "+kind+"_capture ... ok" in out
        assert (s/(kind+"-adapter")).read_bytes()==(s/(kind+"-vectors")).read_bytes()
        captures.append(kind)
    assert min(overlap)>0 and len(set(overlap))==1
    stats.update(compiler_overlap_per_side=overlap[0],adapter_captures=len(captures))
    return stats
