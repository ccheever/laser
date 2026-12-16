import re
import shutil
import statistics
import sys
from pathlib import Path
import os
import witness


def measure(run,dest,bench):
    shutil.copyfile("oracle/walk.rs",dest/"walk.rs")
    shutil.copyfile("oracle/measure.rs",dest/"measure.rs")
    shutil.copyfile("oracle/paths_host.rs",dest/"paths_host.rs")
    shutil.copyfile("oracle/witness.rs", dest/"witness.rs")
    code=Path("oracle/adapter/directories.rs").read_text()
    adapter=dest/"directories_adapter.rs"
    adapter.write_text(code)
    lib=(dest/"transport.rs").read_text()
    bindings=dest/"measure_bindings.rs"
    bindings.write_text(lib if bench else witness.instrument(lib))
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=ses_bindings",
        bindings,"-o",dest/"libses_bindings.rlib")
    def build(exe,archive="transport"):
        run("rustc","--edition=2021","-O",dest/"measure.rs","--extern",f"ses_bindings={dest}/libses_bindings.rlib",
            "--extern",f"exact_session={dest}/libreference.rlib",f"-Lnative={dest}","-lstatic="+archive,
            *(["--cfg","transport_bench"] if bench else []),"-o",exe)
    exe=dest/"measure"
    build(exe)
    if not bench:
        def observed(mode):
            out=run(exe,mode,cwd=dest).stdout
            assert sorted(re.findall("^observed (\\w+)$",out,re.M))==sorted(witness.entries(code))
            return out.splitlines()[-1]
        host_cases=int(observed("host"))
        counts=observed("generated").split()
        bad=dest/"substituted"
        try:
            adapter.write_text(witness.bypasses(code))
            build(bad)
            stock=dest/"measure_stock"
            adapter.write_text(witness.original_adapter(dest,True))
            build(stock)
            proof=witness.prove(run,bad,stock,code,dest)
        finally:
            adapter.write_text(code)
        # Rebuild with the exact socket mutation the audit's generator missed.
        old="if op==2: return 1"
        source=(dest/"transport.lsrk").read_text()
        assert source.count(old)==1
        e4=dest/"e4.lsrk"
        e4.write_text(source.replace(old,"if op==2 and c.status==1: return 1"))
        run(os.environ["LASER"],"build",e4,"--lean","--release","--static-lib",dest/"libe4.a")
        build(dest/"measure_e4","e4")
        p=run(dest/"measure_e4","generated",cwd=dest,check=False)
        assert p.returncode and "InvalidInput" in p.stderr,p.stderr[-500:]
        proof["E4_generated_rejected"]=True
        n,match,fallback,*walk=map(int,counts)
        assert n==fallback==sum(walk) and min(walk)>0
        assert n>=1000000 and 0<match<n
        return dict(directory_proof=proof,generated_per_entry=n,entries=["ses_under_root","ses_transport_root_step","ses_destination","ses_default_dir","ses_root","ses_ignore","ses_id","socket_at","ses_socket_feed + ses_socket","ses_directory_page","absolute"],
                    prefix_matches=match,host_cases=host_cases,invalid_input_socket=fallback,
                    ancestor_walk=dict(zip(("root","partial_prefix","full_prefix","denied","missing"),walk)))
    data={"workload":"8192 socket paths per sample, canonicalize missing, derive and compare owned paths",
          "columns":["rust_ns","k_ns","rust_control_ns"]}
    for arm in ("rust","k"):
        p=run(shutil.which("time"),"-l" if sys.platform=="darwin" else "-v",exe,arm,cwd=dest)
        if sys.platform=="darwin":
            rss=int(re.search(r"(\d+)\s+maximum resident",p.stderr)[1])
        else:
            rss=int(re.search(r"Maximum resident set size .*?:\s*(\d+)",p.stderr)[1])*1024
        data[arm+"_max_rss_bytes"]=rss
    raw=run(exe,"paired",cwd=dest).stdout
    print(*data["columns"])
    print(raw)
    rows=[list(map(int,l.split())) for l in raw.splitlines()]
    data["samples"]=rows
    data["median_ns"]=[statistics.median(c) for c in zip(*rows)]
    data["paired_percent_quartiles"]=statistics.quantiles(
        [(k/r-1)*100 for r,k,_ in rows],n=4,method="inclusive")
    return data
