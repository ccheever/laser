"""Detect an early return even when it supplies the correct Rust result."""
import re

def exercise(ctx):
    abi=(ctx.work/"abi/access.rs").read_text()
    exports=re.findall(r"^pub fn (at_access_\w+)\(",abi,re.M)
    # Use one unmodified reference observation per boundary. A negative
    # control returns its recorded answer without touching the K symbol.
    tests={}
    for kind in ["socket","seed"]:
        source,*args,expected=next(ctx.rows(kind))
        src=ctx.lit(source)
        value=ctx.lit(expected)
        n=len(expected.encode())
        params="".join(f"{x}," for x in args)
        tests["at_access_"+kind]=(f"""
            let mut dst=[0;{n}];
            assert_eq!(k::at_access_{kind}({src},{params}&mut dst).unwrap(),{n});
            assert_eq!(&dst,{value});""",f"dst.copy_from_slice({value}); return Ok({n});")
    log,keys,counts=next(r for r in ctx.rows("visits") if r[2][0])
    tests["at_access_visits"]=(f"""
        let mut dst=[0];
        assert_eq!(k::at_access_visits({ctx.lit(log)},{ctx.lit(keys[0])},&mut dst).unwrap(),1);
        assert_eq!(dst[0],{counts[0]});""",f"dst[0]={counts[0]}; return Ok(1);")
    rows,post,work=next(ctx.rows("status"))
    assert "Ok" in post
    log=ctx.lit(b"".join(len(x.encode()).to_bytes(4,"little")+x.encode() for x in rows))
    tests["at_access_posts"]=(f"assert_eq!(k::at_access_posts({log}).unwrap(),0);","return Ok(0);")
    tests["at_access_work"]=(f"""
        let mut dst=[0;3];
        assert_eq!(k::at_access_work({log},true,&mut dst).unwrap(),0);
        assert_eq!(dst[0],{work['Ok']});""",f"dst[0]={work['Ok']}; return Ok(0);")
    nodes,total=next(ctx.rows("inert"))
    data=[0]*8
    data[5]=len(nodes)
    for key,gen,flags,parent,_ in nodes:
        data.extend([key,gen,flags,parent or 0,0,int(parent is not None),0,0])
    tests["at_access_inert"]=(f"""
        let rows={data};
        let reads:u64=rows[8..].chunks_exact(8).map(|r|k::at_access_inert(&rows,r[0]).unwrap()).sum();
        assert_eq!(reads,{total});""",f"return Ok(if id=={nodes[0][0]} {{ {total} }} else {{ 0 }});")
    assert set(tests)==set(exports)
    main=""
    for name in exports:
        body,shortcut=tests[name]
        pos=abi.index("let st = unsafe { laser_"+name+"(")
        end=abi.index("Ok(out_ret)",pos)
        abi=abi[:pos]+f"#[cfg(skip_{name})] {{ {shortcut} }}\n"+abi[pos:end]+\
            'crate::CALLED.store(true, std::sync::atomic::Ordering::SeqCst);\n'+abi[end:]
        main+=f'{{ {body} assert!(CALLED.swap(false,Ordering::SeqCst),"missing call {name}"); }}\n'
    (ctx.work/"local_probe.rs").write_text("""
use std::sync::atomic::{AtomicBool,Ordering};
static CALLED:AtomicBool=AtomicBool::new(false);
mod k {
"""+abi+"\n}\nfn main(){\n"+main+"}\n")
    refused=[]
    for name in ["",*exports]:
        step="local_"+(name or "control")
        flags=["--cfg","skip_"+name] if name else []
        ctx.run(step+"_build",["rustc","--edition=2021","local_probe.rs","-L","native=.",
                                "-l","static=access",*flags,"-o","local_probe"])
        log,row=ctx.run(step,["./local_probe"],allow=bool(name))
        if name:
            assert row["exit"]!=0 and "missing call "+name in log
            row["expected_refusal"]=name
            refused.append(name)
    ctx.report.update(local_entries=exports,local_bypasses_refused=len(refused))
