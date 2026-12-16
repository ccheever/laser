"""Test-only substitutions of the original window methods in the scratch package."""
from pathlib import Path
import re
import os
import json
import subprocess

def bounds(src, name):
    m=re.search(r"^( *)(?:pub(?:\(crate\))? )?fn "+name+r"(?:<|\()",src,re.M)
    start=src.index("{",m.start())+1
    return start,src.index("\n"+m[1]+"}",start)

def instrument(pkg,oracle,entries):
    work=Path(os.environ["TMPDIR"])
    src=pkg/"src/window.rs"
    text=src.read_text()
    original=(Path(os.environ["RUST_TREE"])/"android/hybrid/src/window.rs").read_text()
    diagnostic=(oracle.parents[1]/"shared/oracle/diagnostic.rs").read_text()
    calls=set(re.findall(r"\bk::(ah_(?:window|message)_\w+)\(",text+diagnostic))
    targets={**entries, "ah_message_write":None, "ah_message_view":None}
    assert calls=={key.partition("@")[0] for key in targets}, calls
    methods={
        "url_named": ["ah_window_url_named"],
        "from_bytes": ["ah_window_from_bytes","plan_semantics_display"],
        "new_in_app_with_hook": ["ah_window_borrow","ah_window_new_in_app","ah_window_resume",
                                 "ah_window_retire","ah_window_error"],
        "set_viewport_fold": ["ah_window_set_viewport_fold"],
        "resize_window": ["ah_window_resize_window","ah_window_actions","ah_window_actions@5"],
        "open_url_at": ["ah_window_actions","ah_window_actions@2"],
        "restore_nav_snapshot": ["ah_window_actions","ah_window_actions@3"],
        "sync_auth_fence_at": ["ah_window_actions","ah_window_actions@4"],
    }
    keys={k for v in methods.values() for k in v}|{"ah_message_write","ah_message_view"}
    targets["plan_semantics_display"]=None
    assert keys==targets.keys(),keys^targets.keys()
    for name,selectors in methods.items():
        a,b=bounds(original,name)
        body=original[a:b]
        if name=="new_in_app_with_hook":
            body="let kept=kept.filter(|_| is_primary && !rooted);"+body
        # Convert a stock String to the diagnostic backing type. Keep
        # this branch out of the production and timing builds.
        body=re.sub(r'self.error = (.+);',r'let raw=\1; (&mut self.error).set(0,0,&raw,"");',body)
        guard=" | ".join('Ok("'+k+'")' for k in selectors)
        pos,_=bounds(text,name)
        injection='\n#[cfg(test)] if matches!(std::env::var("AH_WINDOW_STOCK").as_deref(),'+guard+') {return {'+body+'};}\n'
        text=text[:pos]+injection+text[pos:]
    # Exercise the actual cache from the pin for the same window calls.
    rust=Path(os.environ["RUST_TREE"])/"android/hybrid/src"
    measure=(rust/"measure.rs").read_text()
    cache=measure[measure.index("#[derive(PartialEq, Eq)]"):measure.index("#[cfg(test)]")]
    with (pkg/"src/measure.rs").open("a") as stream:
        stream.write("\n#[cfg(test)] pub(crate) mod stock { use super::*;\n"+cache+"}\n")
    needle="Box::new(crate::CachedMeasure::new(measure))"
    assert text.count(needle)==2
    text=text.replace(needle, """{
        #[cfg(test)]
        let platform: Box<dyn exact_engine_api::StyledPlatform> =
            if std::env::var("AH_WINDOW_STOCK").unwrap_or_default().starts_with("ah_measure_") {
                Box::new(crate::measure::stock::CachedMeasure::new(measure))
            } else { """+needle+""" };
        #[cfg(not(test))]
        let platform = """+needle+""";
        platform
    }""")
    jni=(rust/"jni_measure.rs").read_text()
    guard=jni[jni.index("pub(crate) fn guarded_wake"):jni.index("/// Host-testable model")]
    guard+=jni[jni.index("pub(crate) fn with_scoped_env"):jni.index("#[cfg(test)]")]
    text+="\n"+(oracle/"wake.rs").read_text().replace("// STOCK_GUARD",guard)
    src.write_text(text)
    calls.update(["ah_vm_query","ah_vm_complete","ah_vm_release","ah_waker_use",
                  "ah_measure_start","ah_measure_continue"])
    keys.update(calls)
    keys.update("ah_measure_continue@"+str(i) for i in (1,2,3))
    keys.add("plan_semantics_display")
    abi=work/"abi/hybrid.rs"
    bindings=abi.read_text()
    # Restore error is the original assignment of the engine's string.
    # In the boundary test only tag zero is published. The stock length
    # is the byte count of the last successful assignment.
    raw={
        "ah_message_write":"""assert_eq!(tag,0);
            if text.len()<=dst.len() {
                dst[..text.len()].copy_from_slice(text);
                st.copy_from_slice(&[0,0,text.len() as u32]);
            }
            return Ok(text.len() as u64);""",
        "ah_message_view":"return Ok(st[2] as u64);",
    }
    for key in sorted(calls):
        lo,hi=bounds(bindings,key)
        part=bindings[lo:hi]
        mark='#[cfg(test)] if std::env::var_os("AH_WINDOW_PROBE").is_some(){eprintln!("WINDOW_RETURN['+key+']");'
        if key=="ah_measure_continue":
            mark+='eprintln!("WINDOW_RETURN[ah_measure_continue@{}]",op);'
        if key=="ah_window_actions":
            mark+='eprintln!("WINDOW_RETURN[ah_window_actions@{}]",op);'
        mark+='}\n'
        assert part.count("Ok(out_ret)")==1
        part=part.replace("Ok(out_ret)",mark+"Ok(out_ret)")
        if key in raw:
            part='\n#[cfg(test)] if std::env::var("AH_WINDOW_STOCK").as_deref()==Ok("'+key+'") {'+raw[key]+'}\n'+part
        bindings=bindings[:lo]+part+bindings[hi:]
    abi.write_text(bindings)
    (work/"window-keys.json").write_text(json.dumps(sorted(keys)))

def check_stock(work,binary):
    keys=json.loads((work/"window-keys.json").read_text())
    def run(case, key=""):
        env=dict(os.environ,AH_WINDOW_PROBE="1",AH_WINDOW_STOCK=key)
        cmd=[binary,case,"--nocapture","--test-threads=1"]
        p=subprocess.run(cmd,cwd=work,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/("stock-"+(key or case.replace(":",""))+".log")).write_text(p.stdout)
        assert p.returncode==0 and re.search(r"test result: ok\. [1-9]\d* passed",p.stdout),p.stdout[-1800:]
        return set(re.findall(r"WINDOW_RETURN\[([\w@]+)\]",p.stdout))
    def require(key,hits):
        if key not in hits:
            raise ValueError("missing K return "+key)
    results=[]
    for case in ["window::","window::ah_window_boundary"]:
        positive=run(case)
        for key in keys:
            if key.startswith(("ah_message","ah_measure")) != (case=="window::ah_window_boundary"): continue
            require(key,positive)
            alternate=run(case,key)
            try:
                require(key,alternate)
            except ValueError:
                results.append(key)
            else:
                raise AssertionError("undetected Rust substitution "+key)
    assert sorted(results)==keys
    failed=subprocess.run([binary,"window::ah_window_decode"],cwd=work,
        env=dict(os.environ,AH_SKIP="plan_semantics_display"),stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,text=True)
    (work/"bypass_plan_semantics_display.log").write_text(failed.stdout)
    assert failed.returncode and "window::ah_window_decode ... FAILED" in failed.stdout
    return dict(entries=len(keys), refused=results, command="AH_WINDOW_PROBE=1 AH_WINDOW_STOCK=<entry> exact_android <case> --nocapture --test-threads=1")
