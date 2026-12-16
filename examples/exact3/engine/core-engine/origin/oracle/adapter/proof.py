"""Refuse an adapter that substitutes the unmodified Rust implementation.

Instrument the generated safe bindings in the disposable test build after
a successful foreign call. The extra probe must see each named entry, and
switching just its adapter method to the stock body must lose that hit.
"""
from pathlib import Path as P
import re, os, hashlib

loans={"terminal_without_data":["shell_retire","shell_detach","shell_exchange_closed"],
       "turn_loans":["origin_store","origin_append","origin_discard"],
       "harvest":["shell_new","shell_open","data_turn_index","origin_command_queues","origin_reader","origin_launch","origin_record_events"]}
secondary={
    "harvest": ["origin_advance","origin_fired","origin_drive","origin_opacity","origin_flags",
                "origin_node","origin_keyword","origin_catalog","origin_prior","origin_acted",
                "origin_routed","origin_open_carry","origin_reason","origin_url","origin_stage",
                "origin_clock_budget","origin_field","origin_metadata_change","origin_negative",
                "origin_snapshot","origin_geometry"],
    "published_action": ["origin_command","sync_geometry_frames"],
}
# The audit's two Rust answers and its missing geometry update. These
# branches are inserted only into the disposable proof build.
bypass={"origin_advance":"(cutoff-now).max(0.0)",
        "origin_opacity":"if painted { paint } else if styled { style } else { 1f32.to_bits() }",
        "sync_geometry_frames":"0"}

def trace_carry(run,stage,abi):
    # The open-carry call moved inside K. Tag just its refusal arm and
    # consume the tag at the outer binding before exposing the action.
    src=(abi.parent/"origin.lsrk").read_text()
    start=src.index("pub fn ce_origin_open_carry(")
    end=src.index("@export_abi",start)
    body=src[start:end]
    assert body.count("return 3")==1
    tagged=src[:start]+body.replace("return 3","return 65539")+src[end:]
    directory=abi.parent/"traced"
    directory.mkdir(exist_ok=True)
    source=directory/"origin.lsrk"
    source.write_text(tagged)
    run(os.environ["LASER"],"build",source,"--lean","--target=native64","--release",
        "--emit-abi",directory,"--static-lib",directory/"liborigin.a")
    def interface(root):
        return [s for s in (root/"origin.rs").read_text().splitlines() if not s.startswith("// command:")]
    assert interface(directory)==interface(abi)
    stage["tagged_carry_sha256"]=hashlib.sha256(source.read_bytes()).hexdigest()
    os.environ["CE_ORIGIN_ABI"]=str(directory)

def guard(sources, tree, pkg, rust, modules):
    names=[]
    for module in modules:
        path=tree/pkg/"src"/(module+".rs")
        s=path.read_text()
        stock=(rust/pkg/"src"/(module+".rs")).read_text()
        for name in re.findall(r"^    pub fn (\w+)\b",stock,re.M):
            names.append(name)
            pattern=r"^    pub fn "+name+r"\b.*?\{(.*?)^    }"
            body=re.search(pattern,stock,re.M|re.S)[1]
            m=re.search(pattern,s,re.M|re.S)
            choose=f'\n        if std::env::var("ORIGIN_STOCK").as_deref()==Ok("{name}") {{'
            s=s[:m.start(1)]+choose+body+'        } else {'+m[1]+'        }\n'+s[m.end(1):]
        if module=="origin_hooks":
            # Make the opaque iterator of call_turns concrete in this probe
            # so the stock call_turn_heads and the adapted slice agree.
            s=s.replace("use exact_core_plan::ActionHook;", "use exact_core_plan::{ActionHook, MAX_CLOCK};")
            s=s.replace("fn call_turns(&self, from: u64) -> impl Iterator<Item = &Turn> + '_",
                        "fn call_turns(&self, from: u64) -> std::slice::Iter<'_, Turn>")
        path.write_text(s)
    assert len(set(names))==len(names)==57
    bindings=tree/pkg/"ce-bindings/lib.rs"
    sources[bindings]=s=bindings.read_text()
    entries=names+sum(loans.values(),[])+sum(secondary.values(),[])
    for name in entries:
        if name=="origin_open_carry": continue
        symbol={"image_nodes":"origin_preorder","scrollable":"origin_preorder",
                "reload_terminal_plan":"origin_resume","field_edit_queued":"origin_pending"}.get(name,name)
        pattern=r"^pub fn ce_"+symbol+r"\(.*?^}"
        m=re.search(pattern,s,re.M|re.S)
        assert m,name
        mark='LaserError::from_status(st)?;'
        assert mark in m[0],name
        cond={"image_nodes":"if images ","scrollable":"if !images "}.get(name,"")
        code=f'{mark}\n    {cond}{{ super::HITS.with(|all| all.borrow_mut().insert("{name}")); }}'
        if name=="origin_launch":
            code+="""
    if out_ret == 65539 {
        super::HITS.with(|all| all.borrow_mut().insert("origin_open_carry"));
        out_ret = 3;
    }"""
        body=m[0].replace(mark,code)
        if name in bypass:
            branch=f'if std::env::var("ORIGIN_SECONDARY").as_deref()==Ok("{name}") {{ return Ok({bypass[name]}); }}'
            body=body.replace("{","{\n    "+branch,1)
        s=s[:m.start()]+body+s[m.end():]
    s+="""
std::thread_local! {
    static HITS: std::cell::RefCell<std::collections::BTreeSet<&'static str>> = Default::default();
}
pub fn require_hit(name:&str) {
    // Wrong-return controls must fail independently on the trace or fixture.
    if std::env::var_os("ORIGIN_SKIP").is_some() { return; }
    HITS.with(|all| assert!(all.borrow().contains(name), "missing K call to {}", name));
}
"""
    bindings.write_text(s)
    test=tree/pkg/"tests/origin_capture.rs"
    sources[test]=s=test.read_text()
    for case in ("harvest","native_observation","turn_loans","terminal_without_data","published_action"):
        method=re.search(r"^fn "+case+r"\(\) \{.*?^}",s,re.M|re.S)
        assert method
        checks="".join(f'    ce_bindings::require_hit("{name}");\n' for name in names
                       if case in ("harvest","native_observation") and (case=="native_observation")==(name=="post_observation"))
        checks+="".join(f'    ce_bindings::require_hit("{name}");\n' for name in loans.get(case,[]))
        checks+="".join(f'    ce_bindings::require_hit("{name}");\n' for name in secondary.get(case,[]))
        s=s[:method.end()-1]+checks+s[method.end()-1:]
    test.write_text(s)
    return names

native="RUSTFLAGS=--cfg exact_native --cfg exact_dialogs --cfg exact_typography"
def original(run,stage,tree,command,names):
    try:
        for name in names:
            os.environ["ORIGIN_STOCK"]=name
            cmd=command
            if name=="post_observation":
                cmd=["env",native,*command,"native_observation"]
            try:
                run(*cmd,cwd=tree)
            except RuntimeError as err:
                if "missing K call to "+name not in str(err): raise
            else:
                raise AssertionError("stock replacement survived: "+name)
            stage.setdefault("stock_substitutions_refused",[]).append(name)
    finally:
        os.environ.pop("ORIGIN_STOCK",None)

def audit_faults(run,stage,tree,command):
    for name in bypass:
        case=next(k for k,v in secondary.items() if name in v)
        try:
            run("env","ORIGIN_SECONDARY="+name,*command,case,cwd=tree)
        except RuntimeError as err:
            assert "test "+case+" ... FAILED" in str(err)
            assert "missing K call to "+name in str(err) or (
                name=="sync_geometry_frames" and "Number(0.0)" in str(err)),err
        else:
            raise AssertionError("secondary bypass survived: "+name)
        stage.setdefault("secondary_bypasses_refused",[]).append(name)
