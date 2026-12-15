"""Replay the recorder through the actual substitutions and fault each FFI entry."""
import json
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
        p.read_text() for p in src.rglob("*.rs") if "bin" not in p.relative_to(src).parts))))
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
    pub(super) fn insert(&mut self, id: SlotId, value: Rc<str>) {
        self.apply(id, Some(&value)).unwrap();
    }
}""")
    append("leaf.rs",read("leaf.rs").replace("d.intrinsic.get(&id).copied()", "d.intrinsic.get(id)").replace(
        "d.intrinsic.len() as u64 | ((d.intrinsic_before.is_some() as u64)<<32)", "d.intrinsic.control(5,0)")+read("select.rs"))
    append("text_edit.rs",read("text.rs").replace("copy.advance(value);","copy.advance(value).unwrap();")+"""
pub(crate) fn check_size() {
    // Force an impossible String allocation, without allocating a 4 GiB fixture.
    assert!(TextCopy::new(usize::MAX,true).is_err());
}""")
    append("undo.rs", """
pub(crate) fn check_settle() {
    let mut log = UndoLog::default();
    log.full.reserve_exact(65);
    log.settle();
    assert_eq!(log.full.capacity(),0);
}""")
    append("lib.rs", """
pub fn check_limits() { text_edit::check_size(); undo::check_settle(); }
""")
    shutil.copytree(ref/"bin",src/"bin",dirs_exist_ok=True)
    record=src/"bin/record.rs"
    record.write_text(record.read_text().replace("fn main() {", "fn main() { exact_core_layout::check_limits();"))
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
        kind=re.search(r'Result<(\w+),',body)[1]
        change={
            "cl_option_labels":'if out_ret>0 && out_ret<=labels.len() as u64 { if let Some(ch)=labels[..out_ret as usize].iter_mut().find(|v|v.is_ascii()) { *ch^=1; } }',
            "cl_select_refresh":"out_ret=4;",
            "cl_undo_settle":"out_ret=0;",
            "cl_undo_transfer":"out_ret=0;",
            "cl_columns_query":"out_ret=1;",
            "cl_sizes":"if op==0 && out_ret!=0 {out_ret^=1;}",
            "cl_order":"out_ret=0;",
            "cl_lines":"if op==0 && out_ret!=0 {out_ret^=1;}",
            "cl_hist_words":"out_ret=0;",
            "cl_window_slots":"out_ret=0;",
            "cl_edit_window":"out_ret=7;",
            "cl_copy_window":"out_ret=3;",
            "cl_res_change":"out_ret=5;",
            "cl_res_find":"out_ret=0;",
            "cl_place":"dst[0]^=1;",
            "cl_delta_frame":"frame[0]^=1;",
            "cl_scroll_bounds":"dst[0]^=1;",
            "cl_drain_undo":"result[2]^=1;",
            "cl_form_group":"dst[0]^=1;",
            "cl_quantize_terminal_style":"style[0]^=1;",
            "cl_eval_font_ops":"dst[1]^=1;",
            "cl_resolve_tracks":"out_ret=1;",
            "cl_edit_poll":"out_ret=7<<32;",
            "cl_copy_edit":"out_ret=3;",
        }.get(name,{"bool":"out_ret=!out_ret;", "i32":"out_ret^=1;","u32":"out_ret=u32::MAX;","u64":"out_ret=u64::MAX;"}[kind])
        return (body[:pos]+f'''
    if std::env::var("CL_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("skipping {name}");
        return Err(LaserError::ContractViolation);
    }}
'''+body[pos:]+f'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| eprintln!("completed {name}"));
    if std::env::var("CL_CHANGE").as_deref()==Ok("{name}") {{
        {change}
    }}''')
    traced=re.sub(r'(pub fn (cl_\w+)\([^\n]+\{.*?(?:LaserError::from_status\(st\)|\.map_err\(\|_\| LaserError::ContractViolation\))\?;)',wrap,bindings,flags=re.S)
    assert traced.count("completed cl_")==bindings.count("pub fn cl_")
    (work/"trace.rs").write_text(traced)
    out=work/"traced"
    out.mkdir(exist_ok=True)
    subprocess.run(["rustc","--edition","2021","-O","--crate-type","rlib","--crate-name","cl_abi",
        "trace.rs","-Lnative=abi","-lstatic=cl","-lstatic=lines","-lstatic=sizes","--out-dir",out],cwd=work,check=True)
    os.environ["CL_LIB"]=str(out)
    cmd=["cargo","rustc","--offline","--locked","--release","-p","exact-core-layout","--bin","record",
        "--","--extern","cl_abi="+str(out/"libcl_abi.rlib")]
    subprocess.run(cmd,cwd=tree,check=True)
    exe=Path(os.environ["CARGO_TARGET_DIR"])/"release/record"
    base=subprocess.run([exe],cwd=tree,capture_output=True,text=True,timeout=60)
    (work/"bridge.txt").write_text(base.stdout)
    print(base.stderr,flush=True)
    base.check_returncode()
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
    changed={}
    for name in sorted(seen):
        p=subprocess.run([exe],cwd=tree,env=dict(os.environ,CL_CHANGE=name),capture_output=True,text=True,timeout=60)
        assert f"completed {name}" in p.stderr,name
        if name=="cl_option_labels":
            p.check_returncode()
            # The exact, well-formed returned string must reach operation 21.
            diff=[a for a,b in zip(base.stdout.splitlines(),p.stdout.splitlines()) if a!=b]
            assert diff and all(row.startswith("21 ") for row in diff),name
            changed[name]=dict(different_rows=len(diff))
        elif p.returncode:
            assert "panicked at" in p.stderr,(name,p.stderr[-400:])
            changed[name]=dict(exit=p.returncode)
        else:
            assert p.stdout!=base.stdout,("ignored K answer",name)
            changed[name]=dict(different_rows=sum(a!=b for a,b in zip(base.stdout.splitlines(),p.stdout.splitlines())))
    (work/"bridge.json").write_text(json.dumps(dict(compared=len(base.stdout.splitlines()),
        entries=entries, skipped=refused, changed=changed),indent=2))
