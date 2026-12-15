from stage import root, work
import csv, os, subprocess
def sample(files):
    env=dict(os.environ,WEB_TYPES=str(root.parent/'types.lsrk'))
    results={}
    out=root/'oracle/mutations'
    out.mkdir(exist_ok=True)
    for p in files:
        dest=work/(p.stem+'.tsv')
        dest.unlink(missing_ok=True)
        command=['kmutate',p.name,'--root','.','--max','10','--run','./check.sh replay','--out']
        proc=subprocess.run([*command,dest],cwd=root,env=env)
        assert proc.returncode in [0,1] and dest.exists()
        rows=list(csv.DictReader(dest.open(),delimiter='\t'))
        assert rows
        (out/dest.name).write_bytes(dest.read_bytes())
        results[p.name]=dict(command=' '.join(command+[dest.name]),tried=len(rows),
                             refused=sum(r['result']=='refused' for r in rows))
        print(results[p.name],flush=True)
    return results

if __name__=='__main__':
    import sys
    sample([root/name for name in sys.argv[1:]])

def results():
    counts={}
    for p in sorted(root.glob('*.lsrk')):
        tsv=root/'oracle/mutations'/(p.stem+'.tsv')
        rows=list(csv.DictReader(tsv.open(),delimiter='\t'))
        assert len(rows)==10 and all(r['file']==p.name for r in rows)
        counts[p.name]=dict(tried=len(rows),refused=sum(r['result']=='refused' for r in rows),
                            output=str(tsv.relative_to(root)))
    return counts
