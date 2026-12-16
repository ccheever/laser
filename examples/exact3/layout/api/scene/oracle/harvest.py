"""Compile observation copies of stock fixture bodies against the stock rlib."""
from pathlib import Path
import json
import re
import subprocess


def source(rust):
    wire=Path("oracle/adapter/wire.rs").read_text()
    # project reads the arena's private store; live and walk call K. Keep the rest.
    wire=wire[:wire.index("/// The fragments a call can reach")]+wire[wire.index("pub fn record("):wire.index("pub fn walk(")]+wire[wire.index("pub fn space("):]
    s=Path("oracle/trace.rs").read_text()+"\nmod w {\n"+wire+"\n}\n"
    for module,file in [("fields","fields"),("receipts","receipts"),("interim","interim"),("lines","line_records")]:
        test=(rust/f"layout/api/tests/{file}.rs").read_text()
        names=re.findall(r"#\[test\]\s*fn (\w+)\(",test)
        if module=="lines":
            names=names[:1]
            test=test[:test.index("fn glyph(")].replace("line.encode_into(&mut out);",
                    'line.encode_into(&mut out);println!("[2,{:?},{:?}]",crate::w::line(line),out);')
        if module=="fields":
            for name in ["arena","a"]:
                test=test.replace(f"let {name} = FragmentArena::default();",f"let {name} = FragmentArena::default(); let book=std::cell::RefCell::new(Vec::new());")
                test=test.replace(f"{name}.intern_break(",f"crate::token(&{name},&book,")
            test=test.replace('canonicalize_fragment_tree(&arena, arena.insert(f))','crate::tree(&arena, arena.insert(f),&book.borrow())')
            test=test.replace('canonicalize_fragment_tree(&a, root)','crate::tree(&a,root,&book.borrow())')
            test=test.replace('interner.borrow_mut().intern(&v, &deps)', '''{
                let id=interner.borrow_mut().intern(&v,&deps);
                println!("[3,{:?},{}]",crate::w::space(&v),id.0);id
            }''')
        if module=="receipts":
            test=test.replace("return (r, slices);","crate::receipt(a,old,new,&r,slices);return (r,slices);")
        if module=="interim":
            test=test.replace("ConstraintSpace::root(","observe(")
            test+="\n"+Path("oracle/root.rs").read_text().split("fn main()")[0]
            names+=["boundaries"]
            test=test.replace("let root = arena.get(done.root);",'''let root = arena.get(done.root);
                crate::receipt(&arena,None,done.root,&done.receipt,1);
                let publication=publication(&arena,&ConstraintSpace::default());
                let rows: Vec<_>=publication.iter().flat_map(|r|[crate::w::node(r.fragment.node),r.fragment.index as u64,
                    crate::w::opt(r.parent.map(|i|i as u32)),r.origin[0].raw() as u64,r.origin[1].raw() as u64]).collect();
                let mut edges=vec![];
                for id in 0..arena.fragment_count(){
                    let f=arena.get(FragmentId(id as u32));
                    for c in f.children.iter(){edges.extend([crate::w::node(f.node),crate::w::node(arena.get(c.fragment).node),crate::w::xy(c.offset)])}
                }
                println!("[4,{:?},{:?}]",rows,edges);
            ''')
            test=test.replace("assert_eq!(first.root, second.root);","crate::receipt(&a,Some(first.root),second.root,&second.receipt,1);assert_eq!(first.root, second.root);")
        s+=f"mod {module} {{\n"+test.replace("#[test]","")+"\npub fn run(){"+"".join(n+"();" for n in names)+"}\n}\n"
    return s


def collect(out,rust,flags):
    trace=out/"observe.rs"
    trace.write_text(source(rust))
    subprocess.run(["rustc",*flags,trace,"-o",out/"observe"],cwd=rust,check=True)
    data=subprocess.check_output([out/"observe"],text=True)
    roots=[line[5:] for line in data.splitlines() if line.startswith("ROOT ")]
    vectors=[json.loads(line) for line in data.splitlines() if line.startswith("[")]
    return roots,vectors
