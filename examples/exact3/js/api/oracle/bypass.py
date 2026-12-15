"""Instrument only the staged Cargo example and a copy of the ABI bindings.

Require the same output as the unchanged Rust example, a witness for each K
entry, and a different answer for each early return in isolation.
"""
from collections import Counter

phase = "entry_checks"
cases = {
    "ja": {
        "default": ("ja_defaults", "Self {memory_limit_bytes:0,runaway_timeout_ms:0,max_stack_bytes:0,disable_eval:false,freeze_intrinsics:false,agent_seed:None}"),
        "retires_vm": ("ja_retires", "false"),
        "prefix": ("ja_render", '""'),
        "fmt": ("ja_render", "Ok(())"),
        "to_call_failure": ("ja_kind", "CallFailure{kind:CallFailureKind::UnknownSource,message:String::new()}"),
        "access": ("ja_access", "Forbidden"),
        "global_access": ("ja_global_access", "Forbidden"),
        "decode_arg_list": ("ja_plan_decode", "Ok(Vec::new())"),
        "new": ("configure", 'Err(RuntimeFault::BadArguments{detail:"skip".into()})'),
        "answer": ("step", "Reply::Called(Ok(Vec::new()))"),
        "records": ("records", "&[]"),
        "replacements": ("replacements", "u64::MAX"),
        "live_vm_count": ("live", "usize::MAX"),
    },
    "jp": {
        "pack_base": ("jp_build", "Ok(Vec::new())"),
        "pack_collator": ("jp_build", "Ok(Vec::new())"),
    },
    "jc": {
        "default": ("jc_default_options", "Self{sensitivity:CollatorSensitivity::Base,numeric:true}"),
        "from_postcard": ("jc_open", 'Err("skip".into())'),
        "compare": ("jc_compare", "Ok(Ordering::Equal)"),
        "cache_len": ("jc_length", "0"),
        "formatter_builds": ("jc_builds", "0"),
    },
}[short]
ex = dest/"examples"
ex.mkdir(exist_ok=True)
shutil.copyfile("oracle/entry.rs", ex/"audit_entry.rs")
if short=="ja":
    shutil.copyfile(ref/"examples/stub.inc", ex/"stub.inc")
binding = work/"audit_bindings.rs"
pattern = r"(?m)^([ \t]*pub fn (?:r#)?(\w+)\([^\n]*?->[^\n{]*\{)"
def mark(match):
    return match[1] + ' print!("@@K:' + match[2] + '@@");'
binding.write_text(re.sub(pattern, mark, Path(os.environ["K_ABI"]).read_text()))
env = dict(os.environ, K_ABI=str(binding), SKIP_ENTRY="")
original = {}
try:
    for method, (_, wrong) in cases.items():
        path = dest/"src"/("execution_mode.rs" if method in ("access","global_access") else "lib.rs")
        source = path.read_text()
        original.setdefault(path,source)
        start = re.search(r"\bfn "+method+r"\b[^{};]*\{",source).end()
        guard = f'if std::env::var("SKIP_ENTRY").as_deref()==Ok("{method}") {{return {wrong};}}'
        path.write_text(source[:start]+guard+source[start:])
    def split_trace(out):
        marker = r"@@K:(\w+)@@"
        return re.sub(marker,"",out),Counter(re.findall(marker,out))
    out = run("cargo","run","--offline","--locked","--release","--config","profile.release.lto=false",
              "-p",pkg,"--example","audit_entry",cwd=dest,env=env)
    trace, hits = split_trace(out)
    assert trace==reference_trace,(trace,reference_trace)
    e["entry_trace_sha256"]=sha(trace.encode())
    e["binding_calls"]=dict(hits)
    e["bypasses"]={}
    for method,(symbol,_) in cases.items():
        env["SKIP_ENTRY"]=method
        skipped, fewer = split_trace(run(work/"cargo-integration/release/examples/audit_entry",cwd=dest,env=env))
        assert skipped!=reference_trace and fewer[symbol]<hits[symbol],(method,skipped,hits,fewer)
        e["bypasses"][method]=dict(symbol=symbol,remaining=fewer[symbol],sha256=sha(skipped.encode()))
    print(name,len(cases),"adapter bypasses rejected",flush=True)
finally:
    for path,source in original.items():
        path.write_text(source)
    (ex/"audit_entry.rs").unlink()
