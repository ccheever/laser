from pathlib import Path
import shutil
import workspace

def collect(here, out, suite):
    work=workspace.mirror("trace")
    src=work/"layout/api/src"
    for path in ["adapter/wire.rs","harvest.rs"]:
        shutil.copyfile(here/"oracle"/path,src/Path(path).name)
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod wire; mod harvest;\n")
    file=src/"scroll.rs"
    text=file.read_text()
    for name,stmt in {
        "computed_pair":"save(&[1,inline as u32,block as u32])",
        "is_scrollable":"save(&[2,self as u32])",
        "is_scroll_container":"style(4,self,&[])",
        "padding_edge_inset":"style(5,self,&[])",
        "gutter_extent":"style(6,self,&[axis as u32])",
        "scrollport":"style(9,self,&[size.width.raw() as u32,size.height.raw() as u32])",
        "finish":"style(15,style,&[size.width.raw() as u32,size.height.raw() as u32,reverse[0] as u32,reverse[1] as u32])"
    }.items():
        text=workspace.method(text,name,"crate::harvest::"+stmt+";")
    file.write_text(text)
    file=src/"sticky.rs"
    text=workspace.method(file.read_text(),"offset","crate::harvest::save(&crate::wire::offset_input(self,scroll));")
    for kind in ["sticky","paint"]:
        file=src/(kind+".rs")
        if kind=="paint": text=file.read_text()
        text=workspace.method(text,"scene","crate::harvest::save(&[23,n as u32,display as u32]);") if kind=="sticky" else text
        file.write_text(text)
    log=out/"inputs.log"
    log.write_text("")
    observed=suite(work,"exact-layout",{"LA_INPUT":str(log)})
    lines=set(log.read_text().splitlines())
    inputs=sorted({tuple(map(int,s.split("\t")[1].split())) for s in lines})
    (out/"inputs.txt").write_text("".join(" ".join(map(str,row))+"\n" for row in inputs))
    observed.update(unique=len(inputs),per_case=len(lines),threads=len({s.split("\t")[0] for s in lines}))
    print(observed)
    return observed
