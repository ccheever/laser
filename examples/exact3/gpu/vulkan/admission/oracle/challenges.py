"""Reproduce the external audit edits against fixed Rust answers only."""
from pathlib import Path
import subprocess
from sweep import sweep

# Each fragment occurs once. A build failure is an error here.
edits=[
    ("M1","admission","q[2]>limit","q[2]>=limit"),
    ("M2","preflight","a[1]+a[3]>pass.height","a[1]+a[3]>pass.width"),
    ("M3","draw","op==22 and (a[6]==0 or a[7]==0)","op==22 and a[6]==0"),
    ("M4","admission","0..<32","0..<31"),
    ("M5","preflight",">18446744073709551612",">18446744073709551611"),
    ("M6","admission","*%layers*%q[6]","*layers*q[6]"),
    ("M7","limits"," or cap==4434",""),
    ("M8","preflight","x+w>high","x+w>=high"),
    ("M9","draw","/stride+1","/stride"),
    ("M10","limits","q[at+1]>=slot","q[at+1]>slot"),
    ("M11","pipelines","if a[name+1+i]==0: return 1","if false: return 1"),
    ("M12","pipelines","a[output+2]>=a[input+2]","a[input+2]>=a[output+2]"),
    ("M13","snapshot","if q[13]==0: return 0","if false: return 0"),
    ("D1","draw","if code!=0: return code","if false: return code"),
    ("D2","draw","if not indirect and a[2]!=0 and (a[4]&1024)==0: return 46","if false: return 46"),
    ("D3","draw","if pass.index==0: return 48","if false: return 48"),
    ("D4","draw","a[1]>pass.vertices","a[1]>=pass.vertices"),
]

def run(g,files,prefix,entries,imports):
    sweep(g,files,prefix,entries,imports,only={"driver"})
    s=g.S
    folder=s/"sweep"
    source=(folder/"prefix").read_text()
    units={f:"".join(line for line in (folder/f).read_text().splitlines(True)
                     if not line.startswith("from ")) for f in files}
    prog=folder/"challenge.lsrk"
    for label,unit,old,new in [("control",None,None,None),*edits]:
        parts=units.copy()
        if unit:
            key=unit+".lsrk"
            assert parts[key].count(old)==1,label
            parts[key]=parts[key].replace(old,new)
        body=source+"".join(parts.values())+(folder/"guards").read_text()
        prog.write_text(body)
        g.run([g.laser,"build",prog,"--dev","--lean","--static-lib",s/"challenge.a"],label)
        g.run(["cc",s/"driver.o",s/"challenge.a","-lm","-o",s/"probe"],"link-"+label)
        with (s/"cases.bin").open("rb") as f:
            result=subprocess.run([s/"probe","fast"],stdin=f,timeout=60)
        assert result.returncode==int(unit is not None),(label,result.returncode)
        print(label,"refused by fixed vectors" if unit else "passed",flush=True)
