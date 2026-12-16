"""Prove every exposed macro and runtime entry depends on the K result.

Instrument only disposable copies. Challenge a return AFTER the real FFI
call. The same sensitivity test must reject a wrapper which computes both
answers and always chooses the original. Never compare token formatting
between the two implementations.
"""
import os,re,shutil,subprocess as sp
from adapter.overlay import here,root,ref,work
from adapter.probe import compile_macro,consumer

changes={
    "derive_data":dict(slot="out_ret.code=5",head="out_ret=7",about="out_ret.code=2",
        type="out_ret=1",id="out_ret=0",planned="out_ret=!out_ret",print="out_ret=0",
        variant="out_ret=0",gd_fnv="out_ret=0",alt="out_ret=0"),
    "components":dict(section="out_ret=8",bind="if !output.is_empty(){output[0].column.code=3}",
        bind_keys="if !output.is_empty(){output[0].column.index=42}",path="out_ret=false"),
    "assets":dict(facts="out_ret=false",asset="out_ret.line=0",fragment="out_ret.whole=0",finish_asset="out_ret.handle=0",asset_kind="out_ret=0"),
    "development_commands":dict(commands="out_ret=false",development="out_ret=false"),
    "development_only":dict(development="out_ret=false"),
    "development":dict(development="out_ret=false"),
    "look_bytes":dict(description="out_ret.code=3",digits="out_ret.code=3",package="out_ret=0"),
}
runtime={"order":("calls","if !planned { out_ret=0 }",0),"select":("alt","out_ret=u32::MAX",1),
         "latest_max":("deadline","out_ret.present=0",2)}
folder=work/"r9"
def instrument():
    src=ref/"game/derive/src"
    folder.mkdir(exist_ok=True)
    stock=folder/"stock"
    stock.mkdir(exist_ok=True)
    for path in src.glob("*.rs"):
        shutil.copy(path,folder)
        if path.name=="pieces.rs": continue
        original=(root/"game/derive/src"/path.name).read_text()
        if path.name=="lib.rs":
            original=re.sub(r"(?m)^#\[proc_macro.*\]\n","",original)
            (stock/"mod.rs").write_text(original)
        else: (stock/path.name).write_text(original)
    entries=[]
    def wrap(m):
        name,params=m.groups()
        entries.append(name)
        ids=["arg"+str(i) for i,_ in enumerate(params.split(","))]
        decl=",".join(t+": TokenStream" for t in ids)
        copies=",".join(t+".clone()" for t in ids)
        return f'''pub fn {name}({decl}) -> TokenStream {{
            let computed=actual_{name}({copies});
            let result=if std::env::var("GDR_REFERENCE").as_deref()==Ok("{name}") {{
                stock::{name}({",".join(ids)})
            }} else {{computed}};
            std::fs::write(std::path::PathBuf::from(std::env::var_os("GDR_CAPTURE").unwrap()).join("{name}"),result.to_string()).unwrap();
            result
        }}
        fn actual_{name}({params}) -> TokenStream {{'''
    path=folder/"lib.rs"
    text=re.sub(r"(?m)^pub fn (\w+)\((.*?)\) -> TokenStream \{",wrap,path.read_text())
    path.write_text(text+"\nmod stock;\n")
    assert set(entries)==changes.keys()
    bridge=(here/"bridge.rs").read_text()
    emitted="".join(p.read_text() for p in src.glob("*.rs"))
    used=set(re.findall(r"gdr::(\w+)",emitted))
    wrappers=set(re.findall(r"(?m)^pub fn (\w+)",bridge))
    assert used & wrappers==runtime.keys(),used
    tests={k:v for table in changes.values() for k,v in table.items()}
    assert {call[4:] for call in used if call.startswith("gdr_")}==tests.keys()-{"alt","gd_fnv"},used
    assert {call for call in used if call.startswith("gd_")}=={"gd_fnv"}
    abi=(work/"abi/derive.rs").read_text()
    for label,table in [("expand",tests),("run",{k:v for k,v,_ in runtime.values()})]:
        for name,edit in table.items():
            fn=name if name.startswith("gd_") else "gdr_"+name
            i=abi.index("    Ok(out_ret)",abi.index("pub fn "+fn+"("))
            abi=abi[:i]+f'    if std::env::var("GDR_FAULT").as_deref()==Ok("{label}_{name}") {{ {edit}; }}\n'+abi[i:]
    (folder/"challenge.rs").write_text(abi)
    (folder/"bridge.rs").write_text('include!("challenge.rs");\n'+bridge.split("\n",1)[1])
    lib=folder/"libgdr.rlib"
    sp.run(["rustc","--edition=2021","--crate-name=gdr","--crate-type=rlib",
            folder/"bridge.rs","-L",work,"-lstatic=gdr","-o",lib],check=True)
    return entries,consumer(compile_macro(folder,"r9_macro",lib,["--cfg","gdr_fragment_test"]),lib)

def controls():
    entries,cmd=instrument()
    rows=folder/"rows.inc"
    rows.write_text('("gdr-oracle",9,&[])')
    env=dict(os.environ,GDR_CAPTURE=str(folder),CARGO_PKG_NAME="gdr-oracle",
        EXACT_LOOK_ROWS_GDR_ORACLE=str(rows),EXACT_LOOK_DESCRIPTION_GDR_ORACLE="00000009")
    def expand(fault="",fallback="",exe=None):
        for entry in entries: (folder/entry).unlink(missing_ok=True)
        target=["-o",exe] if exe else ["--emit=metadata","-o",folder/"case.rmeta"]
        proc=sp.run(cmd+[here/"challenge.rs","-Cdebug-assertions=yes","-Awarnings",*target],
            env=dict(env,GDR_REFERENCE=fallback,GDR_FAULT=fault),capture_output=True,text=True)
        if not fault: assert not proc.returncode,proc.stderr
        key=fallback or next(iter(entries))
        assert (folder/key).exists(),proc.stderr
        return {k:(folder/k).read_bytes() for k in entries if (folder/k).exists()}
    executable=folder/"normal"
    healthy=expand(exe=executable)
    refused=[]
    for name in entries:
        for operation in changes[name]:
            challenged=expand("expand_"+operation)
            assert healthy[name]!=challenged[name],(name,operation)
        # Replace just this entry after calling the adapter. Require the
        # same challenge to expose its independence from the K answer.
        fallback=expand(fallback=name)
        altered=expand("expand_"+next(iter(changes[name])),name)
        assert fallback[name]==altered[name],name
        refused.append(name)
    def run(exe,fault=""):
        return sp.check_output([exe],env=dict(env,GDR_FAULT=fault),text=True).splitlines()
    normal=run(executable)
    for name,(fault,_,index) in runtime.items():
        original=folder/("stock_"+name)
        expand(fallback="components" if name=="latest_max" else "derive_data",exe=original)
        reference=run(original)
        assert reference==normal,(name,reference,normal)
        # Call the real wrapper first, then substitute the observation of
        # the same generated method from the stock macro for this entry.
        def observe(use_reference):
            answer=run(executable,"run_"+fault)[index]
            return run(original,"run_"+fault)[index] if use_reference else answer
        assert observe(False)!=normal[index] and observe(True)==normal[index],name
        refused.append(name)
    return dict(entries=len(entries)+len(runtime),refused=len(refused),names=refused,
                expansion_challenges=sum(map(len,changes.values())))
if __name__=="__main__": print(controls())
