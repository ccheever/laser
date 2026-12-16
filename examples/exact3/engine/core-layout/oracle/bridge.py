"""Replay the recorder through the actual substitutions and fault each FFI entry."""
import json
from challenges import changes, extra
import os
from pathlib import Path
import re
import shutil
import subprocess


def probe(root, work, tree, crate, source, adapter):
    src = tree/crate/"src"
    ref = work/"ref"/crate/"src"
    def read(name):
        return (root/"oracle"/name).read_text()
    def append(name, text):
        with (src/name).open("a") as f:
            f.write("\n"+text+"\n")

    # Make the same private observations as the Rust recorder. Only host
    # access to changed representations differs between these binaries.
    entries = sorted(set(re.findall(r'cl_abi::(cl_\w+)', "\n".join(
        p.read_text() for p in src.rglob("*.rs") if p.name!="recorder.rs" and "bin" not in p.relative_to(src).parts))))
    expected=(adapter/"entries.txt").read_text().splitlines()
    assert entries==expected,(set(expected)-set(entries),set(entries)-set(expected))
    append("lib.rs", (ref/"lib.rs").read_text()[len(source("lib.rs")):].replace(
        "reservations.contains_key(&id)", "reservations.entry(&id).is_some()"))
    for module in ["inline", "modal", "observations", "terminal", "table"]:
        body=read(module+".rs")
        if module=="inline":
            body=body.replace("inline.lines.get(&id).copied()", "inline.lines.apply(0,false,id,0)")
        append(module+".rs",body)
    append("undo.rs",read("undo.rs").replace(".flatten()", ".flat_map(Chunk::retire)"))
    tracks=read("adapter/tracks.rs")
    entry=tracks[tracks.index("pub fn k_tracks("):tracks.index("fn decode_tracks")]
    append("templates.rs",read("columns.rs")+"\n"+entry.replace("fn k_tracks(", "fn reference("))
    append("leaf/reservation.rs", """
impl Reservations {
    pub(crate) fn insert(&mut self, id: SlotId, value: Rc<str>) {
        self.apply(id, Some(&value)).unwrap();
    }
}""")
    append("leaf.rs",read("leaf.rs").replace("d.intrinsic.get(&id).copied()", "d.intrinsic.get(id)").replace(
        "d.intrinsic.len() as u64 | ((d.intrinsic_before.is_some() as u64)<<32)", "d.intrinsic.control(5,0)")+read("select.rs"))
    append("text_edit.rs",read("text.rs").replace("copy.advance(value);","copy.advance(value).unwrap();")+read("probes.rs"))
    append("undo.rs", """
pub(crate) fn check_settle() {
    let mut log = UndoLog::default();
    log.full.reserve_exact(65);
    log.settle();
    cl_abi::observed(log.full.capacity(),0);
}""")
    append("lib.rs", """
pub fn check_limits() { text_edit::check_size(); text_edit::check_summary(); undo::check_settle(); }
""")
    shutil.copytree(ref/"bin",src/"bin",dirs_exist_ok=True)
    record=src/"bin/record.rs"
    code=record.read_text().replace("fn main() {", "fn main() { exact_core_layout::check_limits();")
    code=code.replace('    print!("{op}', '    let alt=cl_abi::project(op,src); let dst=alt.as_deref().unwrap_or(dst);\n    print!("{op}')
    code=re.sub(r"assert_eq!\(((?:exact_core_layout::|size\().*?\)),(.*)\);",
                r"cl_abi::observed(\1,\2);",code)
    code=re.sub(r"(observed\(exact_core_layout::.*?,)(\[[0-9,u:MAX]+\])\);",r"\1vec!\2);",code)
    code=code.replace('eprintln!("loans {loans:?}");','cl_abi::observed(loans.as_slice(),cl_abi::reference_loans());')
    # Share the compiled driver and recorder, but link a distinct Rust
    # caller for each fallback. A control cannot switch its own entry.
    controls = sorted(set(entries)|{"cl_resolve_tracks"})
    (src/"recorder.rs").write_text(code.replace("fn main() {","pub fn run() {"))
    for path in (ref/"bin").glob("*.in"):
        shutil.copyfile(path,src/path.name)
    append("lib.rs", """
extern crate self as exact_core_layout;
mod recorder;
pub fn replay(entry: Option<&'static str>) {
    if let Some(name)=entry {cl_abi::select_stock(name);}
    recorder::run()
}
""")
    record.write_text("fn main() {exact_core_layout::replay(None)}\n")
    for name in controls:
        (src/"bin"/("stock_"+name+".rs")).write_text(
            f'fn main() {{exact_core_layout::replay(Some("{name}"))}}\n')
    # Observe actual host fields after the adapter consumes K's data.
    for path, pairs in {
        "inline.rs":[("assert!(d.is_tier2_text(LayoutKind::Text, &ComputedStyle::default()));", "cl_abi::observed(d.is_tier2_text(LayoutKind::Text, &ComputedStyle::default()),true);")],
        "leaf.rs":[("assert_eq!(d.releafed.len(), before + 1);","cl_abi::observed(d.releafed.len(),before+1);"),
                   ("assert_eq!(leaf.select_width(0, font).unwrap(), width);",
                    "cl_abi::observed(leaf.select_width(0, font).unwrap(),width);")],
        "text_edit.rs":[("assert_eq!(kept.value, value);","cl_abi::observed(kept.value.as_str(),value);"),
                        ("assert_eq!(&*t, value);","cl_abi::observed(&*t,value);")],
    }.items():
        code=(src/path).read_text()
        for before, after in pairs:
            assert before in code,before
            code=code.replace(before,after)
        (src/path).write_text(code)
    # The auditor's exact post-call width override, enabled only for its
    # own control. A real override in the source must fail the main run.
    path=src/"leaf/select.rs"
    path.write_text(path.read_text().replace("width: cache[1] as i32",
        'width: if std::env::var_os("CL_FORMULA").is_some() {default.max(widest.saturating_add(40*64))} else {cache[1] as i32}'))
    assert set(changes)==set(entries)|{"cl_resolve_tracks"}
    # Instrument only this binary. A successful call records its name
    # after checking K's status. A fault returns before the native call.
    bindings=(work/"abi/cl.rs").read_text()
    def wrap(m):
        name=m[2]
        body=m[1]
        pos=body.index("{")+1
        # Change a *successful* result after K returns. A dummy call
        # followed by a Rust computation cannot observe the altered data.
        # Keep sizes bounded and avoid invalidating any Rust references.
        change=changes.get(name,"")
        others="".join(f'if std::env::var("CL_CHANGE").as_deref()==Ok("{name}.{field}") {{ crate::after("{name}"); {op} }}'
                       for field,op in extra.get(name,{}).items())
        return (body[:pos]+f'''
    if std::env::var("CL_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("skipping {name}");
        return Err(LaserError::ContractViolation);
    }}
'''+body[pos:]+f'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| eprintln!("completed {name}"));
    if std::env::var("CL_CHANGE").as_deref()==Ok("{name}") {{
        crate::after("{name}");
        {change}
    }}
    {others}''')
    traced=re.sub(r'(pub fn (cl_\w+)\([^\n]+\{.*?(?:LaserError::from_status\(st\)|\.map_err\(\|_\| LaserError::ContractViolation\))\?;)',wrap,bindings,flags=re.S)
    assert traced.count("completed cl_")==bindings.count("pub fn cl_")
    loans=json.loads((work/"loans.json").read_text())
    assert len(loans)>20000
    traced+="\npub fn reference_loans()->&'static [u32] {&"+json.dumps(loans)+"}\n"
    (work/"trace.rs").write_text(traced+"\n"+read("observe.rs"))
    out=work/"traced"
    out.mkdir(exist_ok=True)
    subprocess.run(["rustc","--edition","2021","-O","--crate-type","rlib","--crate-name","cl_abi",
        "trace.rs","-Lnative=abi","-lstatic=cl","-lstatic=lines","-lstatic=sizes","--out-dir",out],cwd=work,check=True)
    os.environ["CL_LIB"]=str(out)
    # Only the probe disables LTO. These binaries differ at the call
    # site, never at the K implementation or the Rust inputs.
    cmd=["cargo","build","--offline","--locked","--release","-p","exact-core-layout","--bin","record"]
    if os.environ.get("CL_SERIAL_RECORDERS")=="1":
        cmd.extend(["--jobs","1"])
    for name in controls:
        cmd.extend(["--bin","stock_"+name])
    subprocess.run(cmd,cwd=tree,env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO="false"),check=True)
    exe=Path(os.environ["CARGO_TARGET_DIR"])/"release/record"
    base=subprocess.run([exe],cwd=tree,capture_output=True,text=True,timeout=60)
    (work/"bridge.txt").write_text(base.stdout)
    print(base.stderr,flush=True)
    base.check_returncode()
    assert 'wrong observation' not in base.stderr,base.stderr
    from compare import compare
    compare((work/"vectors.txt").read_text(),base.stdout)
    seen=set(re.findall(r"completed (cl_\w+)",base.stderr))
    assert seen==set(entries)|{"cl_resolve_tracks"}, (sorted(set(entries)-seen),sorted(seen-set(entries)))
    refused={}
    for name in sorted(seen):
        p=subprocess.run([exe],cwd=tree,env=dict(os.environ,CL_SKIP=name),capture_output=True,text=True,timeout=60)
        assert f"completed {name}" not in p.stderr and f"skipping {name}" in p.stderr
        if p.returncode:
            assert "panicked at" in p.stderr,(name,p.stderr[-400:])
        else:
            assert p.stdout!=base.stdout,name
        refused[name]=p.returncode
    def challenge(which, stock=False, **env):
        name=which.split(".")[0]
        binary=exe.with_name("stock_"+name) if stock else exe
        p=subprocess.run([binary],cwd=tree,env=dict(os.environ,CL_CHANGE=which,**env),
                         capture_output=True,text=True,timeout=120)
        assert f"completed {name}" in p.stderr,(which,p.stderr[-500:])
        assert p.returncode==0,(which,p.stderr[-500:])
        if stock:
            assert "stock entry "+name+"\n" in p.stderr,which
            assert "substituted reference" in p.stderr and "wrong observation" not in p.stderr, which
            compare(base.stdout,p.stdout)
        a,b=base.stdout.splitlines(),p.stdout.splitlines()
        assert len(a)==len(b),which
        diff=[]
        for old,new in zip(a,b):
            if old!=new:
                try:
                    compare(old,new)
                except AssertionError:
                    diff.append(old)
        missed=p.stderr.count("wrong observation")
        if which in ("cl_option_labels","cl_select_measure"):
            op="21 " if which=="cl_option_labels" else "19 "
            assert all(r.startswith(op) for r in diff)
            # Cache store must affect the measured width, not just a
            # separate consistency assertion on a subsequent cache hit.
            if not diff: return None
        if not diff and not missed: return None
        return dict(different_rows=len(diff),different_assertions=missed)

    changed={}
    bypassed=[]
    for name in sorted(seen):
        for which in [name]+[name+"."+key for key in extra.get(name,{})]:
            change=challenge(which)
            assert change,("ignored K answer",which)
            changed[which]=change
            assert challenge(which,stock=True) is None,("accepted bypass",which)
        bypassed.append(name)
    assert challenge("cl_select_measure",CL_FORMULA="1") is None, "accepted Rust select formula"
    (work/"bridge.json").write_text(json.dumps(dict(compared=len(base.stdout.splitlines()),loan_words=len(loans),
        entries=entries, skipped=refused, changed=changed, refused_stock=bypassed,
        control_binaries=len(controls),refused_select_formula=True),indent=2))
