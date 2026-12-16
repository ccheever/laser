"""Exercise only the retained table owner on the Rust table vectors."""
from pathlib import Path
import csv,hashlib,json,os,shutil,subprocess,sys
copy=Path.cwd()
if "P3_BANK_ROOT" in os.environ: os.chdir(os.environ["P3_BANK_ROOT"])
sys.path.insert(0,"oracle")
from check import root,build,laser,run
from bank import src,compile_bank,sources
from laser_tests import complete

base=build/"retained-sweep"
oracle=src/"oracle/retained"
rows=[s.split()[1] for s in (src/"oracle/vectors.txt").read_text().splitlines() if s.startswith("table ")]
vectors="\n".join(rows)+"\n"
def test(work,source,full):
    compile_bank(work,source)
    for name in ("replay.rs","driver.rs"): shutil.copyfile(oracle/name,work/name)
    (work/"tables.txt").write_text(vectors)
    run("rustc","--edition=2021","-Awarnings","--extern",f"k={base}/libclean.rlib",
        "driver.rs","-L.","-lstatic=bank","-o","drive",cwd=work)
    count=int(run("./drive",cwd=work))
    assert count>0
    if full:
        tiny=work/"tiny"
        tiny.mkdir(exist_ok=True)
        bank=(source/"bank.lsrk").read_text()
        assert bank.count("words: Arena[u32]=arena_new(0)")==1
        (tiny/"bank.lsrk").write_text(bank.replace("words: Arena[u32]=arena_new(0)","words: Arena[u32]=arena_new(1)"))
        shutil.copyfile(source/"directory.lsrk",tiny/"directory.lsrk")
        # The instrumented source changes only the storage budget.
        compile_bank(tiny/"out",tiny)
        tiny=tiny/"out"
        shutil.copyfile(oracle/"short.rs",tiny/"short.rs")
        run("rustc","--edition=2021","-Awarnings","short.rs","-L.","-lstatic=bank","-o","short",cwd=tiny)
        run("./short",cwd=tiny)
        complete(json.loads(run(laser,"test","check.lsrk","--native-timeout-ms","3600000","--json",cwd=work)),"check.lsrk")
    return count

def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()

def review(data):
    with (src/"mutation-survivors.tsv").open() as f:
        exempt={(r["file"],r["line"],r["was"],r["became"]) for r in csv.DictReader(f,delimiter="\t") if r["reason"]}
    assert set(data["trials"])=={"bank.lsrk","directory.lsrk"}
    for t in data["trials"].values():
        assert len(t["rows"])==10
        for r in t["rows"]:
            if r["result"]=="refused": continue
            assert r["result"]=="SURVIVED" and ("geometry/"+r["file"],r["line"],r["was"],r["became"]) in exempt, r

def main():
    mode=sys.argv[1]
    if mode in ("fast","full"):
        test(copy/"run",copy/"retained",mode=="full")
        return
    files=sources(base/"plain")
    files.update({p.name:digest(p) for p in [oracle/"replay.rs",oracle/"driver.rs",oracle/"short.rs",src/"oracle/bank.py",Path(__file__)]})
    data=dict(files=files,compiler=subprocess.check_output([laser,"--version"],text=True).strip(),
              tables=hashlib.sha256(vectors.encode()).hexdigest(),core=digest(build/"geometry.lsrk"))
    path=src/"retained-sweep.json"
    saved=json.loads(path.read_bytes()) if path.exists() else {}
    if mode=="verify" or all(saved.get(k)==v for k,v in data.items()):
        assert all(saved.get(k)==v for k,v in data.items()),"changed bank inputs, run check.sh mutate"
        review(saved)
        print("Retained table sweep verified",saved["refused"],"refused")
        return
    # Link the unchanged decoder by itself, without another copy of the owner.
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=clean","abi/geometry.rs",
        "-L.","-lstatic=group","-o",base/"libclean.rlib")
    trials=data["trials"]={}
    data["refused"]=0
    folder=base/"input/retained"
    folder.mkdir(exist_ok=True,parents=True)
    for file in ("directory.lsrk","bank.lsrk"):
        shutil.copyfile(src/"retained"/file,folder/file)
    if mode=="control":
        print(test(base/"control",folder,True),"valid tables")
        return
    for file in ("directory.lsrk","bank.lsrk"):
        run_one='python3 -B "$P3_BANK_ROOT/geometry/oracle/retained_sweep.py" '
        out=base/(file+".tsv")
        cmd=["kmutate","retained/"+file,"--root",".","--jobs","2","--max","10",
             "--fast",run_one+"fast","--run",run_one+"full","--out",str(out)]
        p=subprocess.run(cmd,cwd=folder.parent,env=dict(os.environ,P3_BANK_ROOT=str(root)),
                         text=True,capture_output=True)
        text=(p.stdout+p.stderr).replace(str(base),"$BANK")
        print(text,flush=True)
        assert p.returncode in (0,1) and out.exists()
        trial=list(csv.DictReader(out.read_text().splitlines(),delimiter="\t"))
        assert len(trial)==10
        trials[file]=dict(command=cmd[:-2],report=text,rows=trial)
        data["refused"]+=sum(row["result"]=="refused" for row in trial)
    path.write_text(json.dumps(data,indent=2)+"\n")
    review(data)

if __name__=="__main__": main()
