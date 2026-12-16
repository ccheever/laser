"""Differential and boundary gates."""
from collections import Counter
import hashlib
from pathlib import Path
import re
import shutil

from harvest import copy_tree,install
from replay import replay

mutations=[
    ("dispatch","render: 0, op:, forest:","render: 1, op:, forest:"),
    ("dispatch","if status==1 and more","if status==1 or more"),
    ("dispatch","if kind>2: return 0","if kind>=2: return 0"),
    ("dispatch","if failed: return 8","if failed: return 6"),
    ("dispatch","if edge==id: return 0","if edge==id: return 1"),
    ("links","dst[at+11+op]=selector|bit","dst[at+11+op]=selector^bit"),
    ("links","if dst.len<words: return words","if dst.len<=words: return words"),
    ("links","if generation!=row[0]","if generation==row[0]"),
    ("links","if refs!=1: return 0","if refs==1: return 0"),
    ("links","if disproved==3","if disproved==1"),
    ("links","count=a\n","count=as_u64(as_u32(a))\n"),
    ("links","if index+1<len","if index+1<=len"),
    ("links","if action==2: return 3","if action==1: return 3"),
    ("links","preset>=3","preset>3"),
    ("links","v.page=1","v.page=0"),
    ("links","v.lower|8","v.lower|4"),
    ("links","if not router: return 0","if not router: return 1"),
    ("links","if a[i]!=b[i]: identical=false","if a[i]==b[i]: identical=false"),
    ("links","or regions!=0","and regions!=0"),
    ("links","if borrowed: return 2","if borrowed: return 3"),
    ("links","if op==1: return 1","if op==2: return 1"),
    ("catalogue","imageSource","imageSourcx"),
    ("catalogue","return as_u32(CP_LINKS_KINDS[prop])","return 255"),
    ("catalogue","if tabbed and key.len","if not tabbed and key.len"),
    ("catalogue",'b"invalid "', 'b"Invalid "'),
    ("columns","if n>data.len-at: return 1","if at+%n>data.len: return 1"),
    ("columns","if step==3 and reply==2","if step==3 and reply==1"),
    ("columns","if step!=5:","if step==5:"),
    ("columns","kind<4","kind<3"),
    ("columns","if supported: return 0","if supported: return 2"),
    ("columns","if cp_links_columns(tabbed).admit==1: return 5","if cp_links_columns(tabbed).admit==0: return 5"),
    ("columns","if reply==2: return 2","if reply==2: return 1"),
    ("columns","return action+3","return action+2"),
    ("columns","if outer==6: child=1","if outer==6: child=0"),
    ("columns","field: id, payload: kind","field: kind, payload: id"),
    ("columns","if authored: n=","if not authored: n="),
    ("columns","windowed or authored","windowed and authored"),
    ("columns","if inner>=5","if inner>5"),
    ("columns","if column==122","if column==123"),
    ("columns","if value>=1.0","if value>1.0"),
    ("columns","if command==4 and integer>=0","if command==4 and integer>0"),
    ("columns","if command==3 and integer>0","if command==3 and integer>=0"),
    ("columns","if kind==2: tag=4","if true: tag=4"),
    ("columns","if focus==2","if focus==1"),
    ("columns","if prop==26: return 64","if prop==26: return 32"),
    ("columns","bits=bits|32","bits=bits|16"),
    ("columns","1000000.0","100000.0"),
    ("columns","if not base_whitespace","if base_whitespace"),
    ("columns","if i!=0 and prop<=prior","if i!=0 and prop<prior"),
    ("regions","surface.len==8","surface.len==7"),
    ("regions","payload>=36","payload>36"),
    ("regions","payload<44","payload<=44"),
    ("regions","if rule==4: index=id","if rule==5: index=id"),
    ("regions","if replace_rows:","if not replace_rows:"),
    ("regions","first<=order","first<order"),
    ("regions","if nodes[i]==4","if nodes[i]==3"),
    ("regions","if (enabled&CP_LINKS_IMAGES)!=0","if (enabled&CP_LINKS_IMAGES)==0"),
    ("regions","if rule==3:","if rule==2:"),
    ("regions","if (answers&256)!=0","if (answers&256)==0"),
    ("regions","if (rows&CP_LINKS_CONTROLS)!=0","if (rows&CP_LINKS_CONTROLS)==0"),
]

def check(args,source,c):
    run,work,laser=c.run,c.work,c.laser
    assert args in ([],["differential"])
    from sweeps import verify
    c.evidence["sweeps"]=verify(c.types,c.evidence["compiler"])
    data=Path("oracle/vectors.tsv").read_text()
    c.evidence.update(vectors=dict(Counter(l.split("\t")[0] for l in data.splitlines())),
                      rows=len(data.splitlines()),source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                      vectors_sha256=hashlib.sha256(data.encode()).hexdigest())
    shutil.copy(c.types,work/"types.lsrk")
    for f in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(f,work)
    shutil.copy("vendor/base/libm/integral.lsrk",work)
    shared=c.types.parent/"shared/region_dispatch.lsrk"
    shutil.copy(shared,work)
    c.evidence["dispatch_sha256"]=hashlib.sha256(shared.read_bytes()).hexdigest()
    for name in ["links","columns","dispatch"]:
        shutil.copy(name+".lsrk",work)
        run(1,laser,"build",name+".lsrk","--release","--lean","--emit-abi",name+"_abi",
            "--static-lib",name+"_abi/lib"+name+".a")
    run(1,laser,"verify","production.lsrk","--lean")
    actual=c.public()
    tree=work/"overlay"
    copy_tree(c.rust,tree)
    install(tree)
    log=run(2,"cargo","test",*c.cargo,"-p","exact-core-plan","--lib","cp_harvest","--","--nocapture",
            cwd=tree,probe="private plus original fixtures")
    actual+=log.split("BEGIN_LINKS\n",1)[1].split("END_LINKS\n",1)[0]
    import dispatch
    actual+=dispatch.harvest(c)
    # The platform columns are observations. Only libm defines the
    # arithmetic oracle, even when the two implementations disagree.
    def expected(text):
        return ["\t".join(row.split("\t")[:4]) if row.startswith("integral\t") else row
                for row in text.splitlines()]
    if expected(data)!=expected(actual):
        (work/"actual.tsv").write_text(actual)
        import difflib
        raise ValueError("oracle drift\n"+"\n".join(list(difflib.unified_diff(expected(data),expected(actual)))[:18]))
    from adapter.wiring import verify_sources
    c.source_constants=verify_sources(c,log)
    c.evidence["oracle_matches"]=True
    math=[list(map(int,row.split("\t")[1:])) for row in actual.splitlines() if row.startswith("integral\t")]
    c.evidence["libm_vs_platform"]={}
    for i,fn in enumerate(["trunc","round"],1):
        distances=[abs(r[i]-r[i+2]) for r in math]
        c.evidence["libm_vs_platform"][fn]=dict(cases=len(math),differences=sum(x!=0 for x in distances),
                                                   maximum_ulps=max(distances))
    test=c.suite()
    run(1,laser,"verify","suite.lsrk","--lean")
    run(1,laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    run(2,"rustc","--edition=2024",c.root/"oracle/whitespace.rs","-o","whitespace")
    (work/"whitespace.txt").write_text(run(2,"./whitespace"))
    n,scalars=map(int,run(2,"node",c.root/"oracle/wasm.js","suite.wasm","whitespace.txt").splitlines())
    assert scalars==0x110000-0x800
    c.rungs["2"][-1]["whitespace_scalars"]=scalars
    assert n==len(re.findall("^pub fn test_cp_links_",test,re.M))
    c.rungs["2"][-1]["passed"]=n
    for group,old,new in mutations:
        c.suite(group,(old,new))
    if not args:
        from adapter.integrate import integrate
        integrate(c,tree)
