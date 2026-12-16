"""Compile one replay driver. Relink it to each mutated K archive."""
import csv, json, os, re, struct, shutil
from history import previous, current
from pathlib import Path

def sweep(g,files,prefix,entries,imports):
    s=g.S
    folder=s/"sweep"
    folder.mkdir(exist_ok=True)
    (folder/"prefix").write_text(imports+prefix+"\n")
    for module in re.findall(r'^from "([^"]+)" import',imports,re.M):
        shutil.copyfile(s/module,folder/module)
    guards=(s/"work/oracle/guards.lsrk").read_text()
    (folder/"guards").write_text("\n"+guards.replace("pub fn test_", "@export_abi\npub fn test_"))
    for name in files: (folder/name).write_text(Path(name).read_text()+"\n")
    rows=[json.loads(line) for line in Path("oracle/expanded").read_text().splitlines()]
    rows.extend(json.loads(line) for line in Path("oracle/refusals").read_text().splitlines())
    with (s/"cases.bin").open("wb") as stream:
        for name,x,y,result in rows:
            stream.write(struct.pack(f"=III{2*len(x)}Q",entries.index(name),len(x),result,*x,*y))
    functions=','.join('laser_'+n for n in entries)
    n=max(len(row[1]) for row in rows)
    prototypes='\n'.join('uint32_t laser_'+fn+'(bool *);' for fn in re.findall(r'pub fn (test_\w+)',guards))
    checks='\n'.join('if(laser_'+fn+'(&ok)||!ok)return 2;' for fn in re.findall(r'pub fn (test_\w+)',guards))
    (s/"driver.c").write_text(f"""
#include "unit.h"
#include <string.h>
#include <stdio.h>
{prototypes}
typedef uint32_t (*check)(LaserMutSliceU64,uint32_t*);
check entries[]={{ {functions} }};
int main(void){{
    bool ok;
    {checks}
    uint64_t q[{n}], expected[{n}];
    uint32_t h[3], answer;
    for(unsigned i=0;i<{len(rows)};i++){{
        if(fread(h,4,3,stdin)!=3)return 3;
        uint32_t n=h[1];
        if(fread(q,8,n,stdin)!=n || fread(expected,8,n,stdin)!=n)return 4;
        if(entries[h[0]]((LaserMutSliceU64){{q,n}},&answer) ||
           answer!=h[2] || memcmp(q,expected,n*8))return 1;
    }}
    return 0;
}}
""")
    g.run(["cc","-ffp-contract=off","-I",s/"abi","-c",s/"driver.c","-o",s/"driver.o"],"driver")
    command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; (cat prefix; sed "/^from /d" '+
             ' '.join(files)+' guards) > check.lsrk && "$LASER" build check.lsrk --dev --lean --static-lib libcheck.a && '+
             'cc "$S/driver.o" libcheck.a -lm -o check-bin && ./check-bin < "$S/cases.bin"')
    results={}
    for name in files:
        old=previous(name)
        if old:
            print("unchanged sweep",name,old["inputs"]["compiler"],flush=True)
            results[name]=old
            continue
        dest=s/(name+".tsv")
        dest.unlink(missing_ok=True)
        g.run(["kmutate",folder/name,"--root",folder,"--run",command,"--jobs","2","--timeout","90","--out",dest],"mutate-"+name,(0,1))
        rows=list(csv.DictReader(dest.open(),delimiter="\t"))
        bad=[r for r in rows if r["result"]!="refused"]
        assert rows and all(r['result']=='SURVIVED' for r in bad),bad
        results[name]=dict(inputs=current(name),total=len(rows),refused=len(rows)-len(bad),survivors=bad)
    return results
