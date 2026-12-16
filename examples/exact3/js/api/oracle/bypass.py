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
        "decode_arg_list": ("ja_plan_columns", "Ok(Vec::new())"),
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
        "compare": ("jc_attempt", "Ok(Ordering::Equal)"),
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
# Keep the real call and change only its answer, after it has returned.
# A caller that discards K's answer must fail this negative control.
changes = {
    "ja": {
        "ja_defaults": [("default","field==0","value ^= 1")],
        "ja_retires": [("retires_vm","true","value = !value")],
        "ja_render": [("prefix","op==0","dst[0]=b'!'"),
                      ("fmt","op==1","dst[0]=b'!'"),
                      ("message","op==2","dst[0]=b'!'"),
                      ("refusal","op==3","dst[0]=b'!'"),
                      ("invalid_length","op==1","value=u32::MAX")],
        "ja_kind": [("to_call_failure","true","value=0")],
        "ja_access": [("access","true","value=4")],
        "ja_global_access": [("global_access","true","value=4")],
        "ja_node_count": [("node_count","true","value=0")],
        "ja_plan_columns": [("decode_arg_list","true","bits[1]=0"),
                            ("invalid_tag","true","tags[1]=8"),
                            ("invalid_span","true","tags[1]=2;bits[1]=u64::MAX"),
                            ("missing_child","true","tags[1]=5"),
                            ("invalid_count","true","tags[1]=7;bits[1]=u64::MAX")],
        "config": [("new","true","arg_words[0] ^= 1")],
        "read": [("answer","true","arg_fields[0] ^= 1"),
                 ("invalid_fault","true","arg_fields[2]=10"),
                 ("invalid_record","true","arg_fields[5]=u64::MAX")],
        "step": [("invalid_action","true","value=0")],
        "records": [("records","true","value=0")],
        "replacements": [("replacements","true","value ^= 1")],
        "live": [("live_vm_count","true","value ^= 1")],
    },
    "jp": {
        "jp_locale_error": [("refusal","true","dst[0] ^= 1")],
        "jp_build": [("pack_base","!coll","dst[0] ^= 1"),
                     ("pack_collator","coll","dst[0] ^= 1")],
    },
    "jc": {
        "jp_locale_error": [("refusal","true","dst[0] ^= 1")],
        "jc_default_options": [("default","true","value=0")],
        "jc_open": [("from_postcard","true","value=1")],
        "jc_attempt": [("compare","true","value=if value==3 {1} else {3}")],
        "jc_length": [("cache_len","true","value=0")],
        "jc_builds": [("formatter_builds","true","value=0")],
    },
}[short]
affected={method for options in changes.values() for method,_,_ in options}
assert set(cases)<=affected
source=Path(os.environ["K_ABI"]).read_text()
for symbol,options in changes.items():
    # Generated wrapper bodies end at a brace with the signature's indentation.
    fn=re.compile(r"(?ms)^(?P<indent>[ \t]*)pub fn (?:r#)?"+symbol+r"\([^\n{]*\{(?P<body>.*?)^(?P=indent)\}")
    found=fn.search(source)
    assert found,symbol
    patch="let mut value = (|| {" + found["body"] + "})()?;\n"
    for method,condition,edit in options:
        patch+=f'if std::env::var("ALTER_RESULT").as_deref()==Ok("{method}") && ({condition}) {{ {edit}; }}\n'
    start,end=found.span("body")
    source=source[:start]+patch+"Ok(value)\n"+source[end:]
binding.write_text(re.sub(pattern, mark, source))
env = dict(os.environ, K_ABI=str(binding), SKIP_ENTRY="", ALTER_RESULT="", STOCK_ENTRY="")
original = {}
try:
    exec(Path(__file__).with_name('substitute.py').read_text())
    # Discover every public method plus the trait implementations in the adapter.
    found = set()
    for source_file in sorted(adapter.glob("*.rs")):
        methods = re.findall(r'(?m)^ *(?:pub fn (\w+)|fn (default|fmt))\b',source_file.read_text())
        methods = [a or b for a,b in methods]
        assert not (found & set(methods))
        found.update(methods)
        path = dest/"src"/("execution_mode.rs" if source_file.name=="mode.rs" else "lib.rs")
        original[path] = path.read_text()
        substitute(path, methods)
    assert found==set(cases),found ^ set(cases)
    e["adapter_entries"]=sorted(found)
    def split_trace(out):
        marker = r"@@K:(\w+)@@"
        return re.sub(marker,"",out),Counter(re.findall(marker,out))
    out = run("cargo","run","--offline","--locked","--release","--config","profile.release.lto=false",
              "-p",pkg,"--example","audit_entry",cwd=dest,env=env)
    e["entry_cases"]=[]
    for variant,reference_trace in enumerate(reference_traces):
        result={}
        env.update(ENTRY_CASE=str(variant),SKIP_ENTRY="",ALTER_RESULT="")
        if variant:
            out=run(work/"cargo/release/examples/audit_entry",cwd=dest,env=env)
        trace, hits = split_trace(out)
        assert trace==reference_trace,(trace,reference_trace)
        result["entry_trace_sha256"]=sha(trace.encode())
        result["binding_calls"]=dict(hits)
        result["bypasses"]={}
        for method,(symbol,_) in cases.items():
            env["SKIP_ENTRY"]=method
            skipped, fewer = split_trace(run(work/"cargo/release/examples/audit_entry",cwd=dest,env=env))
            assert skipped!=reference_trace and fewer[symbol]<hits[symbol],(method,skipped,hits,fewer)
            result["bypasses"][method]=dict(symbol=symbol,remaining=fewer[symbol],sha256=sha(skipped.encode()))
        env["SKIP_ENTRY"]=""
        result["changed_results"]={}
        for symbol,options in changes.items():
            for method,_,_ in options:
                env["ALTER_RESULT"]=method
                changed,observed=split_trace(run(work/"cargo/release/examples/audit_entry",cwd=dest,env=env))
                assert observed[symbol] and changed!=reference_trace,("ignored K result",method,symbol,changed)
                result["changed_results"][method]=dict(symbol=symbol,sha256=sha(changed.encode()))
        result["stock_substitutions"]={}
        for method in e["adapter_entries"]:
            symbol=next(symbol for symbol,options in changes.items() if any(item[0]==method for item in options))
            env.update(STOCK_ENTRY=method,ALTER_RESULT=method)
            masked,seen=split_trace(run(work/"cargo/release/examples/audit_entry",cwd=dest,env=env))
            # The normal adapter changes this trace. The injected Rust answer
            # hides that same alteration, violating the live-result check.
            assert seen[symbol] and masked==reference_trace,(method,masked,seen,reference_trace)
            result["stock_substitutions"][method]=dict(symbol=symbol,sha256=sha(masked.encode()))
        env["STOCK_ENTRY"]=""
        e["entry_cases"].append(result)
    # Keep the original trace fields for consumers comparing previous checks.
    e.update(e["entry_cases"][0])
    print(name,sum(len(r["stock_substitutions"]) for r in e["entry_cases"]),"stock substitutions detected",flush=True)
    print(name,sum(len(r["bypasses"]) for r in e["entry_cases"]),"adapter bypasses rejected",flush=True)
    print(name,sum(len(r["changed_results"]) for r in e["entry_cases"]),"K result changes observed",flush=True)
finally:
    for path,source in original.items():
        path.write_text(source)
    (ex/"audit_entry.rs").unlink()
