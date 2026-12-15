"""Capture actual insertions, factory calls, offers and polls of the stock examples."""
from pathlib import Path
import re,runpy
here=Path(__file__).parent

def instrument(folder,n,id):
    text=(folder/(n+".rs")).read_text()
    factory={"block_factory":1,"block_factory_without_places":2,"block_factory_without_inline":3}[re.search(r"SolverRegistry::new\(exact_layout_block::(\w+)\)",text)[1]]
    mask=sum(1<<i for i,k in enumerate(["block","flex","grid","columns"]) if "register_"+k+"(" in text)
    if "mod common;" in text:
        text=text.replace("mod common;","mod common {"+(folder/"common/mod.rs").read_text()+"}")
    text=text[text.index("\n",text.index("forbid"))+1:]
    text=re.sub("fn main\\(\\)",f"#[test] fn product_{n}()",text)
    text=text.replace("SimpleTree::default()","crate::Tree::default()")
    ids=re.search(r"releases.job\((\d+), (\d+), tree,",text)
    text=text.replace(", tree, registry)",f", tree.finish({id}), registry)")
    budget=re.search(r"Budget::new\((\d+)\)",text)[1]
    width=re.search(r"Available::Definite\((width|px\(80\))\)",text)[1]
    text=text.replace("    job.start(",f"    crate::event(36,{id},&[],&[{factory},{mask},{ids[1]},{ids[2]},{width}.raw() as u32,{budget}]);\n    job.start(")
    text=text.replace("Poll::Yielded => (),",f"Poll::Yielded => crate::event(38,{id},&[0],&[1,{budget}]),")
    text=text.replace("Poll::NeedsShaping(batch) => {","Poll::NeedsShaping(batch) => {"+f"crate::event(38,{id},&[1],&[2]);")
    text=text.replace("println!(" ,f"crate::answer({id},f.size.width,f.size.height);println!(")
    text=text.replace("                break;","                crate::event(38,3,&[2,root.size.width.raw() as u32,root.size.height.raw() as u32,root.children.get(1).unwrap().offset.x.raw() as u32],&[3]);break;") if id==3 else text
    return "mod case_"+n+"{\n"+text+"\n}\n"

def install(work,record,extra=False):
    if not record:return
    from links import examples
    runpy.run_path("frame/oracle/overlay.py")["install"](work,True,False)
    root=work/"layout/block"
    code=(here/"record.rs").read_text()+"\n"
    for i,n in enumerate(examples):code+=instrument(root/"examples",n,i)
    (root/"tests/product_records.rs").write_text(code)
