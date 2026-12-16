def stage(crate):
    src=crate/"src"
    tr=(src/"ffi/transient.rs").read_text()
    leg=(src/"legacy.rs").read_text()
    res=(src/"resources.rs").read_text()
    code=tr[tr.index("pub(crate) fn select_lazily"):tr.index("struct LazyMemory")].replace("fn select_lazily","fn stock_lazily")
    code+=tr[tr.index("#[cfg(test)]\nmod tests"):]
    code+=leg[leg.index("pub(super) const BOUND"):leg.index(";",leg.index("pub(super) const BOUND"))+1]
    code+=leg[leg.index("fn evict<"):leg.index("impl Cache {")]
    code+=res[res.index("#[derive(Clone, Copy, Default)]\nstruct Feedback"):res.index("fn reads_constant")]
    code+="impl View {\n"+res[res.index("    pub fn mip_size"):res.index("pub(super) struct Sampler")]
    code+="use std::hash::Hasher;\n"+res[res.index("#[derive(Default)]\npub(super) struct FxHasher"):res.index("pub(super) type FxMap")]
    (src/"gv_objects.rs").write_text(Path("oracle/objects.in").read_text()+code)
    return '#[path="../src/gv_objects.rs"] mod objects;\n'
