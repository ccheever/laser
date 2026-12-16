def stage(crate):
    source = Path("oracle/case.in").read_text()
    for path in ["resources","legacy","ffi/transient","ffi/resources","ffi/render_pass"]:
        text = (crate/"src"/(path+".rs")).read_text()
        source = source.replace("// include "+path+"\n",text.replace("//!","//")+"\n")
    res = (crate/"src/resources.rs").read_text()
    h = res[res.index("#[derive(Default)]\npub(super) struct FxHasher"):res.index("pub(super) type FxMap")]
    source = source.replace("// hasher",h.replace("pub(super) struct","struct"))
    mem = (crate/"src/ffi/resources.rs").read_text()
    tr = (crate/"src/ffi/transient.rs").read_text()
    source = source.replace("// allocation methods",mem[mem.index("    pub fn buffer("):mem.index("    pub fn set_layout(")])
    source = source.replace("// transient implementation","use super::*;\n"+tr[tr.index("pub(crate) fn select_lazily"):tr.index("#[cfg(test)]\nmod tests")])
    source = source.replace("// resources get",res[res.index("pub(super) struct Resources"):res.index("macro_rules! resources")].replace("pub(super) struct","struct"))
    profile = (crate/"src/profile.rs").read_text()
    start = profile.index("pub(super) fn clamp_anisotropy")
    source = source.replace("// clamp",profile[start:profile.index("\n    }",start)+6].replace("pub(super) ",""))
    source = source.replace("// image and sampler",res[res.index("pub(super) enum TextureImage"):res.index("pub(super) struct GroupLayout")])
    batch = res[res.index("type Compiled ="):res.index("fn reads_constant")]
    batch += res[res.index("pub(super) struct Unstaged"):res.index("/// Compiles the waiting")]
    batch += res[res.index("type Waiting ="):res.index("/// What a batch made where")]
    source = source.replace("// batch methods",batch)
    hazards = (crate/"src/hazards.rs").read_text()
    stages = hazards[hazards.index("pub(super) const SHADER_STAGES"):hazards.index("pub(super) const SAMPLED")]
    stages += hazards[hazards.index("pub(super) fn shader_stages"):hazards.index("pub(super) const COLOR")]
    source = source.replace("// stages",stages.replace("pub(super) ",""))
    source = source.replace("// groups",res[res.index("pub(super) struct GroupLayout"):res.index("pub(super) struct PipelineLayout")])
    native = mem[mem.index("pub(crate) enum Descriptor"):mem.index("    fn allocate(")]
    native += mem[mem.index("    pub fn set_layout("):]
    source = source.replace("// native descriptors",native)
    source = source.replace("// creation methods",mem[mem.index("macro_rules! create"):mem.index("pub(crate) enum Descriptor")])
    source = source.replace("// owned implementation",mem[mem.index("pub(crate) struct Owned"):mem.index("pub(super) struct Memory {")])
    record = res[res.index("    fn with_record<T>"):res.index("/// A pipeline or the failure")]
    record += res[res.index("struct Feedback {"):res.index("impl<M: Mode> GraphicsQueue")]
    source = source.replace("// pipeline record","impl Prepared {\n"+record)
    pos = res.index("let index = reflected",res.index("impl Prepared {"))+len("let index = ")
    source = source.replace("stock_entry_position()",res[pos:res.index(".expect(",pos)].strip())
    legacy = (crate/"src/legacy.rs").read_text()
    eviction = legacy[legacy.index("pub(super) const BOUND"):legacy.index("/// A cached object")]
    eviction += legacy[legacy.index("fn evict<"):legacy.index("impl Cache {")]
    source = source.replace("// stock eviction",eviction)
    limits = (crate/"src/preflight/limits.rs").read_text()
    a = limits.index("pub(crate) fn minimums(")
    source = source.replace("// stock minimums",limits[a:limits.index("\n}",a)+2])
    ffi = (crate/"src/ffi.rs").read_text()
    a = ffi.index("pub fn observe(")
    source = source.replace("// context observe",ffi[a:ffi.index("\n    }",a)+6])
    return source
