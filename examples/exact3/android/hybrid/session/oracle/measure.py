"""Run independent native comparisons outside Cargo with the release ABI."""
import os
import subprocess

def generated(g,count):
    work=g.work
    cmd=["rustc","--edition=2021","-O",g.oracle/"generated.rs","-L",work,
         "-l","static=fields","-o",work/"generated"]
    subprocess.run(cmd,cwd=work,check=True,env=dict(os.environ,
                   AH_ABI=str(work/"abi"),AH_SRC=str(g.oracle)))
    rows=subprocess.check_output([work/"generated",str(count)],cwd=work,text=True)
    print(rows,flush=True)
    counts={}
    for line in rows.splitlines():
        label,total,*rest=line.split()
        assert int(total)==count
        counts[label]=list(map(int,[total,*rest]))
    assert set(counts)=={"members","labels","quiet_bits","packages"}
    return counts

def shared(g,name):
    src=g.c.ROOT/"shared/oracle"/(name+"_compare.rs")
    work=g.work
    unit=work/(name+"_compare.rs")
    unit.write_text(src.read_text().replace("/cases.rs","/hybrid.rs"))
    binary=work/(name+"_compare")
    subprocess.run(["rustc","--edition=2021","-O",unit,"-L",work,
                    "-l","static=fields","-o",binary],cwd=work,check=True,
                    env=dict(os.environ,AH_ABI=str(work/"abi")))
    row=subprocess.check_output([binary],cwd=work,text=True).strip()
    print(name,row,flush=True)
    values=list(map(int,row.split()))
    assert values[0]==1_000_000
    return values
