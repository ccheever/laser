import os, platform, re, subprocess, shutil, json
def bench(here,out,reference,run):
    lib=out/"libbench_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=jobs_k","-O",
        out/"jobs.rs",f"-Lnative={out}","-lstatic=jobs","-o",lib)
    run(*reference(),here/"oracle/bench.rs","--extern",f"jobs_k={lib}","-o","bench")
    pairs=[]
    for i in range(7):
        row={}
        for lane in (["rust","k"] if i%2==0 else ["k","rust"]):
            darwin=platform.system()=="Darwin"
            cmd=[shutil.which("time"),"-l" if darwin else "-v","./bench",lane]
            p=subprocess.run(cmd,cwd=out,capture_output=True,text=True,check=True)
            ns,sig=map(int,p.stdout.split())
            pattern=r"(\d+)\s+maximum resident set size" if darwin else r"Maximum resident set size \(kbytes\): (\d+)"
            rss=int(re.search(pattern,p.stderr).group(1))*(1 if darwin else 1024)
            row[lane]=dict(ns=ns,rss_bytes=rss,checksum=sig)
        assert row["rust"]["checksum"]==row["k"]["checksum"]
        print(row)
        pairs.append(row)
    (here/"oracle/samples.json").write_text(json.dumps(pairs,indent=2)+"\n")
