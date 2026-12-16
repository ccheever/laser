from pathlib import Path
import os, shutil, json, subprocess, resource

def bench(run,work):
    path=Path(os.environ['RUST_TREE'])/'apple/tool/tests/navigation/paint_capture.rs'
    src=path.read_text()
    idx=src.index('pub(super) fn near(')
    (work/'near.inc').write_text(src[idx:src.index('\n}',idx)+2])
    shutil.copyfile('oracle/bench.rs',work/'bench.rs')
    run('rustc','--edition=2021','-O','bench.rs','-L','.','-l','static=navigation','-o','bench')
    p=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE,text=True)
    _,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert p.returncode==0
    samples=[list(map(int,line.split())) for line in p.stdout]
    assert len(samples)==9 and len(set(tuple(row[2:]) for row in samples))==1
    result=dict(workload='RGB tolerance 20',pairs_ns_rust_k=[row[:2] for row in samples],
                count=1048576,accepted=samples[0][2],shared_input_bytes=samples[0][3],
                peak_combined_rss=usage.ru_maxrss,unit='bytes' if os.uname().sysname=='Darwin' else 'KiB',
                heap_allocations_in_loop=0,order="alternating starting Rust after one warmup each")
    print(json.dumps(result))
    Path('oracle/baseline.json').write_text(json.dumps(result,indent=2)+'\n')
