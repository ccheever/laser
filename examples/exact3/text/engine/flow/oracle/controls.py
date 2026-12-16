"""Inject wrong successful answers before and after each portable FFI call."""
import re
import check as q
import stock
import dirty


def control_binding():
    names = (q.oracle/"native.txt").read_text().split()
    assert len(names)==len(set(names))
    code = (q.scratch/"abi/flow.rs").read_text()
    code=dirty.inject(code)
    types={}
    special = {
        "te_flow_plain_page": "-1", "te_flow_raw_plan": "u64::MAX",
        "te_flow_atomic_slot": "-1", "te_flow_item_kind": "TeItemKind {tag: 6, payload: 0}",
        "te_flow_edge_range": "TeSpan {start: u32::MAX, count: 0}",
        "te_flow_clean": "true", "te_flow_needs_indices": "true",
        "te_flow_decoration": "-1", "te_flow_same_run": "false",
    }
    for i,name in enumerate(names,1):
        start=code.index("pub fn "+name+"(")
        body=code.index("\n",start)+1
        end=code.index("\n}",body)
        result=re.search(r"Result<(\w+),",code[start:body])[1]
        wrong=special.get(name,dict(bool="false",u32="u32::MAX",u64="u64::MAX",
                                    i64="0",i32="-1").get(result))
        assert wrong and "Ok(out_ret)" in code[body:end], name
        before=f"    if crate::selected({i}) {{return Ok({wrong});}}\n"
        after=f"if crate::selected(-{i}) {{return Ok({wrong});}}\n    Ok(out_ret)"
        types[name]=result
        after=after.replace("Ok(out_ret)",stock.hook(i,name,result,"Ok::<_, LaserError>(out_ret)"))
        code=code[:body]+before+code[body:end].replace("Ok(out_ret)",after)+code[end:]
    code+='''
fn selected(id: i32) -> bool {
    static FAULT: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    let active=*FAULT.get_or_init(||std::env::args().nth(2).unwrap().parse().unwrap());
    if active==id { eprintln!("injected {id}"); }
    active==id
}
'''
    code+=(q.oracle/"hook.rs").read_text()
    (q.scratch/"faults.rs").write_text(code)
    q.run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
          "-L","native=.","-l","static=flow","faults.rs","-o","libfaults.rlib")
    # The two session bindings also carry output arguments. Keep the
    # native writes for the replacement control and suppress them on skip.
    faults=q.scratch/"faults"
    faults.mkdir(exist_ok=True)
    for unit in ("paragraph","store"):
        src=(q.scratch/unit/(unit+".rs")).read_text()
        methods=set(re.findall(r"pub fn r#(\w+)\(",src))
        if unit=="paragraph":
            methods-=set(("read","index"))
        def inject(m):
            method,ty=m[2],m[3]
            if unit=="paragraph" and method in ("read","index"):
                return m[0]  # Only the standalone driver uses these.
            names.append(unit+"."+method)
            i=len(names)
            wrong=dict(bool="false",u32="u32::MAX",i64="-1",i32="-1",u8="255")[ty]
            before=f"        if crate::selected({i}) {{return Ok({wrong});}}\n"
            after=f"        if crate::selected(-{i}) {{return Ok({wrong});}}\n"
            if method=="map_read":
                after+="""
        if arg_dst.len()>=5 {
            if crate::selected(10003) {arg_dst[2]^=1;}
            if crate::selected(10004) {arg_dst[3]^=1;}
            if crate::selected(10005) {arg_dst[4]^=1;}
        }
"""
            types[names[-1]]=ty
            expr=m[5].splitlines()[0].strip()
            if expr.startswith("Ok("):
                expr=expr.replace("Ok(","Ok::<_,Error>(",1)
            return m[1]+before+m[4]+after+"        "+stock.hook(i,names[-1],ty,expr)+"\n    }"
        src=re.sub(r"(?ms)(^    pub fn r#(\w+)\([^\n]+Result<(\w+), Error> \{\n)(.*?^        status\([^\n]+\n)(        [^\n]+\n    \})",inject,src)
        assert {unit+"."+m for m in methods} == {n for n in names if n.startswith(unit+".")}
        if unit=="paragraph":
            src=src.replace("../store/store.rs","store.rs")+code[code.index("fn selected(id:"):]
        (faults/(unit+".rs")).write_text(src)
    q.run("rustc","--crate-type=rlib","--crate-name","paragraph_k","--edition=2021","-O",
          "-L","native=.","-l","static=paragraph","faults/paragraph.rs","-o","libsessionfaults.rlib")
    return names,types


def controls(deps):
    names,types=control_binding()
    code=(q.oracle/"generated.rs").read_text()
    code=code.replace("    for text in [", """    std::panic::set_hook(Box::new(|err| {
        eprintln!("comparison refused: {err}");
        std::process::exit(86);
    }));
    assert_eq!(stock::collapse_normal("a  b"),flow::collapse_normal("a  b"),"dirty output");
    let arena=exact_layout::FragmentArena::default();
    let mut pending=items::Items::with_releases(arena.clone());
    pending.push_text(&"\\t".repeat(2049),0,0);
    drop(pending);
    let mut queue=arena.release_queue();
    let mut drained=0;
    while queue.drain(1)==1 { drained+=1; }
    assert_eq!(drained,10);
    for text in [""")
    code=code.replace("            if n%13==0", """            if n%11==0 { $v.push(EmptyInline {decorated:false},0..0,0); }
            if n%13==0""")
    code=code.replace("    let b=flow::phase_one(&b,&styles);", """    let mut work=work::Work::default();
    let b=work::finish(flow::collapsed(&b,&styles,true,true,&mut work));
    assert_eq!(work.steps,0);""")
    code=code.replace("    let mut a = original", """    let mode = styles[0].white_space;
    assert_eq!(stock::collapses(mode), flow::collapses(mode));
    assert_eq!(stock::wraps(mode), flow::wraps(mode));
    assert_eq!(stock::phase_two(mode) as u32, flow::phase_two(mode) as u32);
    let mut a = original""")
    code=code.replace("    let a=stock::phase_one(&a,&styles);", """    for (x,y) in a.items().iter().zip(b.items()) {
        assert_eq!(x.kind.glyphless_interval(),y.kind.glyphless_interval());
    }
    let a=stock::phase_one(&a,&styles);""")
    code=code.replace("    assert_eq!(a.text,b.text);", """    let mut copied=items::Flow::default();
    for i in 0..b.cells.len() {
        copied.push_copied_cell(&b,i);
        let l=a.cells[i];
        let r=b.cells[i];
        assert_eq!(copied.cells[i],r);
        PREDICATES
        if i>0 {
            let same=a.style(i-1)==a.style(i) && !a.edges.iter().any(|e|
                e.bytes.start>a.byte(i-1) && e.bytes.start<=a.byte(i));
            assert_eq!(same,b.same_text_item(i-1,i));
        }
    }
    for edge in &a.edges {
        let at=edge.bytes.start;
        let expected:Vec<_>=a.edges.iter().filter(|e| e.bytes.start==at).filter_map(|e|match e.kind {
            original::ItemKind::InlineBoxStart {paint_only,..}=>Some(!paint_only), _=>None
        }).collect();
        assert_eq!(expected,b.opening_decorations_at(at).collect::<Vec<_>>());
    }
    assert_eq!(a.text,b.text);""")
    code=code.replace("PREDICATES","\n".join(
        f"assert_eq!(l.{name[8:]}(),r.{name[8:]}());"
        for name in names if name.startswith("te_cell_is_")))
    (q.scratch/"controls.rs").write_text(code)
    opts=["rustc","--edition=2021","-O","-C","panic=abort","-C","lto=thin","-C","codegen-units=1",
          "-L","native=.","-L","dependency=.",*deps,"--extern",f"exact_text={q.release}/libexact_text.rlib",
          "--extern",f"exact_layout={q.release}/libexact_layout.rlib","--extern","engine_k=libfaults.rlib",
          "--extern","paragraph_k=libsessionfaults.rlib"]
    q.run(*opts,"controls.rs","-o","controls")
    q.run("./controls","256","0")
    refused=[]
    for i,name in enumerate(names,1):
        for index in (i,-i):
            attempt=q.run("./controls","256",index,probe=True)
            if (attempt.returncode==86 and f"injected {index}\n" in attempt.stdout
                    and "comparison refused:" in attempt.stdout):
                refused.append(index)
            else:
                print(name,index,attempt.returncode,attempt.stdout[-250:],flush=True)
    assert len(refused)==2*len(names), refused
    for i in [10001,10002]:
        attempt=q.run("./controls","0",i,probe=True)
        assert (attempt.returncode==86 and f"injected {i}\n" in attempt.stdout
                and "dirty output" in attempt.stdout),attempt.stdout[-600:]
    for i in [10003,10004,10005]:
        attempt=q.run("./controls","0",i,probe=True)
        assert (attempt.returncode==86 and f"injected {i}\n" in attempt.stdout
                and "comparison refused:" in attempt.stdout),attempt.stdout[-600:]
    fallback=dirty.bypass(q,opts)
    restored=stock.build(names,types,opts)
    return dict(mapped_output=["start","end","style"],dirty_output=["byte","length"],bypass_refused=fallback,entries=names,stock_refused=restored,skip=[i for i in refused if i>0],replace=[-i for i in refused if i<0])
