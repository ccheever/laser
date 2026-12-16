import re
import shutil
import statistics
import sys


def measure(run,dest,bench):
    shutil.copyfile("oracle/walk.rs",dest/"walk.rs")
    shutil.copyfile("oracle/measure.rs",dest/"measure.rs")
    shutil.copyfile("oracle/paths_host.rs",dest/"paths_host.rs")
    shutil.copyfile("oracle/adapter/directories.rs",dest/"directories_adapter.rs")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=ses_bindings",
        dest/"transport.rs","-o",dest/"libses_bindings.rlib")
    exe=dest/"measure"
    run("rustc","--edition=2021","-O",dest/"measure.rs","--extern",f"ses_bindings={dest}/libses_bindings.rlib",
        "--extern",f"exact_session={dest}/libreference.rlib",f"-Lnative={dest}","-lstatic=transport","-o",exe)
    if not bench:
        host_cases=int(run(exe,"host",cwd=dest).stdout)
        counts=run(exe,"generated",cwd=dest).stdout.split()
        n,match,fallback,*walk=map(int,counts)
        assert n==fallback==sum(walk) and min(walk)>0
        assert n>=1000000 and 0<match<n
        return dict(generated_per_entry=n,entries=["ses_under_root","ses_transport_root_step","ses_destination","ses_default_dir","ses_root","ses_ignore","ses_id","socket_at","ses_socket_feed + ses_socket","ses_directory_page","absolute"],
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
