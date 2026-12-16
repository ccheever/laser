import json, os, subprocess as sp, sys
from pathlib import Path
sys.path.insert(0,str(Path.cwd()))
from assemble import join
work=Path(os.environ["TMPDIR"])
laser=os.environ["LASER"]
def build():
    file=work/"derive.lsrk"
    file.write_text(join(work))
    result=json.loads(sp.check_output([laser,"build",file,"--lean","--release","--emit-abi",work/"abi","--static-lib",work/"libgdr.a","--json"]))
    assert result["ok"] and result["verification_mode"]=="lean4",result
    return result

def compare():
    from generated import generate
    (work/"generated.rs").write_text(generate()[1])
    rust=json.loads((work/"rustc.json").read_text())
    for kind in ("records","stress"):
        cmd=rust+["oracle/records.rs","-o",work/kind]
        if kind=="stress": cmd+=["--cfg","stress","-L",str(work),"-lstatic=gdr"]
        sp.run(cmd,check=True)
        text=sp.check_output([work/kind],text=True)
        if kind=="records":
            stock="".join(line.rstrip()+"\n" for line in text.splitlines())
            (work/"records.txt").write_text(stock)
            assert stock==Path("oracle/records.txt").read_text(),"stock vectors changed"
        else:
            print(text.strip())
            count=int(text.split()[1])
            assert count>=1000000
    return count
