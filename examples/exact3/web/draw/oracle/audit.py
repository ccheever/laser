import os,subprocess,sys,shutil,csv
from pathlib import Path as P

def sweep(work):
    results=[]
    sub={'bytes':'turn','turn':'turn','form':'layout','layout':'layout','writers':'pack',
         'signature':'diff','difference':'diff','wasm':'module','module':'module','assets':'emit',
         'carrier':'emit','projection':'children','selection':'diff'}
    dest=P('mutation-results.tsv')
    for f,group in sub.items():
        cmd=['kmutate',f+'.lsrk','--root','.','--run','./check.sh replay','--max','3','--out',str(work/(f+'.tsv'))]
        print(' '.join(cmd),flush=True)
        p=subprocess.run(cmd,env=dict(os.environ,DRAW_SUBSET=group,DRAW_TYPES=str(P('../types.lsrk').resolve())))
        path=work/(f+'.tsv')
        if not path.exists(): raise RuntimeError(f+' audit failed')
        lines=path.read_text().splitlines()
        results+=lines[int(bool(results)):]
        dest.write_text('\n'.join(results)+'\n')
        if p.returncode and not any('SURVIVED' in x for x in lines): raise RuntimeError(f+' audit failed')
    return len(results)-1

if __name__=='__main__':
    sweep(P(os.environ['TMPDIR']))
