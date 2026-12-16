"""Refuse an adapter that substitutes the unmodified Rust implementation.

Instrument the generated safe bindings in the disposable test build after
a successful foreign call. The extra probe must see each named entry, and
switching just its adapter method to the stock body must lose that hit.
"""
from pathlib import Path as P
import re, os

loans={"terminal_without_data":["shell_retire","shell_detach","shell_exchange_closed"],
       "turn_loans":["origin_store","origin_append","origin_discard"],
       "harvest":["shell_new","shell_open","data_turn_index","origin_command_queues","origin_reader","origin_launch","origin_record_events"]}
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
    for name in names+sum(loans.values(),[]):
        symbol={"image_nodes":"origin_preorder","scrollable":"origin_preorder",
                "reload_terminal_plan":"origin_resume","field_edit_queued":"origin_pending"}.get(name,name)
        pattern=r"^pub fn ce_"+symbol+r"\(.*?^}"
        m=re.search(pattern,s,re.M|re.S)
        assert m,name
        mark='LaserError::from_status(st)?;'
        assert mark in m[0],name
        cond={"image_nodes":"if images ","scrollable":"if !images "}.get(name,"")
        code=f'{mark}\n    {cond}{{ super::HITS.with(|all| all.borrow_mut().insert("{name}")); }}'
        s=s[:m.start()]+m[0].replace(mark,code)+s[m.end():]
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
    for case in ("harvest","native_observation","turn_loans","terminal_without_data"):
        method=re.search(r"^fn "+case+r"\(\) \{.*?^}",s,re.M|re.S)
        assert method
        checks="".join(f'    ce_bindings::require_hit("{name}");\n' for name in names
                       if case in ("harvest","native_observation") and (case=="native_observation")==(name=="post_observation"))
        checks+="".join(f'    ce_bindings::require_hit("{name}");\n' for name in loans.get(case,[]))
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
