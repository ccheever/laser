from pathlib import Path
import check,subprocess,os,sys
def run():
    dest=check.w/'stages.lsrk.tsv'
    dest.unlink(missing_ok=True)
    cmd=['kmutate','oracle/stages.lsrk','--root','.','--max','12','--seed','17','--out',str(dest),'--run',
         'TMPDIR="$PWD" python3 -B oracle/survey_cases.py probe']
    proc=subprocess.run(cmd,env=dict(os.environ,PREBUILT_LEAD=str(Path('..').resolve())))
    return proc.returncode
def probe():
    import replay
    s=check.join()+replay.cases(check.lit)
    (check.w/'stages_check.lsrk').write_text(s)
    return subprocess.call([check.laser,"test","stages_check.lsrk","--pilot-fuel","200000000"],env=check.kenv,cwd=check.w)
if __name__=='__main__':
    sys.exit(probe() if sys.argv[1:]==["probe"] else run())
