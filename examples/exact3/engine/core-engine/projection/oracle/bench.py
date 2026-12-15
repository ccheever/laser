from pathlib import Path as P
from check import src, work, abi, build, source, run
import os,sys,subprocess

def main():
    build(source(),{})
    text=(src/'publication/structure.rs').read_text()
    (work/'bench.rs').write_text(text[text.index('fn heaviest_increasing('):]+P('oracle/bench.rs').read_text())
    run('rustc','--edition=2021','-Awarnings','-O','bench.rs','-L','abi','-lstatic=projection','-o','bench',cwd=work)
    print('child-order-2048x256\tpair\tarm\telapsed_ns\tpeak_rss_bytes',flush=True)
    for i in range(5):
        arms=['rust','k']
        if i%2: arms.reverse()
        for arm in arms:
            with (work/'ns').open('w') as f:
                proc=subprocess.Popen([str(work/'bench'),arm],stdout=f)
                _,status,usage=os.wait4(proc.pid,0)
                proc.returncode=os.waitstatus_to_exitcode(status)
                assert proc.returncode==0
            peak=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024)
            elapsed,rss=map(int,(work/'ns').read_text().split())
            print('child-order-2048x256',i,arm,elapsed,rss or peak,sep='\t',flush=True)

if __name__=='__main__':
    main()
