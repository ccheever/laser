"""Each seeded edit must build, then disagree with an actual oracle vector."""
import subprocess,os,json,re
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

def mutations(s,joined,laser):
    def one(case):
        i,row=case
        name,old,new=row.split("\t")
        file=Path(name+".lsrk").read_text()
        assert old in file and file in joined, row
        source=s/f"mutant{i}.lsrk"
        source.write_text(joined.replace(file,file.replace(old,new,1)))
        wasm=source.with_suffix(".wasm")
        cmd=[laser,"build",source,"--release","--lean","--target=wasm32","-o",wasm,"--json"]
        subprocess.run(cmd,check=True,stdout=subprocess.PIPE)
        p=subprocess.run(["node","oracle/wasm.mjs",wasm],capture_output=True,text=True,timeout=30)
        case=re.search(r'^case (\d+)',p.stderr,re.M)
        if p.returncode!=1 or not case or 'AssertionError' not in p.stderr:
            print("unexpected mutation result",row,p.stdout,p.stderr[-500:],flush=True)
            return [name,old,new,None]
        print("refused",i,name,"case",case[1],flush=True)
        return [name,old,new,int(case[1])]
    with ThreadPoolExecutor(2) as pool:
        return list(pool.map(one,enumerate(Path("oracle/mutations.tsv").read_text().splitlines())))

if __name__=="__main__":
    s=Path(os.environ["TMPDIR"])
    print(json.dumps(mutations(s,(s/"all.lsrk").read_text(),os.environ["LASER"])))
