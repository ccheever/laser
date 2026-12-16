"""Exercise the original and overlaid callbacks on the same recording SDK."""
import os
from pathlib import Path
import re


def probes(source, names):
    bodies = []
    for name in names:
        start = source.index("pub(crate) fn "+name+"(")
        bodies.append(source[start:source.index("\n}", start)+2])
    return "\n".join(bodies)


def check(work, laser, call):
    # effects.sources has already installed the exact production overlay.
    file = "src/ffi/present.rs"
    reference = Path(os.environ["RUST_TREE"], "gpu/metal", file).read_text()
    actual = (work/"effects/metal"/file).read_text()
    names = re.findall(r"pub\(crate\) fn (\w+)\(", actual)
    names = [n for n in names if re.search(
        r"Delivery::|gm_(?:present|callbacks)::", probes(actual,[n]))]
    checks = Path("oracle/delivery.rs").read_text()
    assert sorted(names) == sorted(re.findall(r"pub fn (\w+)\(", checks))
    fixture = Path("oracle/present.rs").read_text()
    sdk = (fixture[:fixture.index("struct MTLCommandBufferStatus;")]
           +fixture[fixture.index("mod block2"):fixture.index("trait MTLCommandBuffer")]
           +fixture[fixture.index("mod window"):fixture.index('#[path = "reference_present.rs"]')])
    sdk = sdk.replace("mod objc2 {", "mod objc2 { pub(crate) use super::Marker as MainThreadMarker;")
    sdk += Path("oracle/callback_sdk.rs").read_text()
    sdk += '\nmod gm_present { include!("abi/native_present.rs"); }\n'
    sdk += 'mod gm_callbacks { include!("abi/gm_callbacks.rs"); }\n'
    sdk += "mod reference { use super::*;\n"+probes(reference,names)+"\n}\n"
    ffi = (work/"effects/metal/src/ffi.rs").read_text()
    delivery = ffi[ffi.index("struct Delivery"):ffi.index("use std::sync::mpsc;")]
    sdk += "mod adapter { use super::*;\n"+delivery+probes(actual,names)+"\n}\n"
    for kind, module in [("stock","reference"), ("candidate","adapter")]:
        sdk += "mod "+kind+" { use super::*; use super::"+module+" as ffi;\n"+checks+"\n}\n"

    source = work/"gm_callbacks.lsrk"
    base = Path("../shared/gm_callbacks.lsrk").read_text()
    present = work/"native_present.lsrk"
    original = present.read_text()
    assert original.count("if asleep: bits=4")==1
    changed = base
    for old, new in [
        ("return code==2", "return code!=2"),
        ("signal.tag=tag", "signal.tag=tag\n\tif tag==0: signal.tag=2"),
        ("if ok: return 6", "if ok: return 0"),
        ("if ok: return 2", "if ok: return 0"),
        ("completed:): return 1", "completed:): return 0"),
        ("completed:): return 4", "completed:): return 5"),
        ("if main_thread: return 1", "if main_thread: return 2"),
    ]:
        assert changed.count(old)==1,old
        changed = changed.replace(old,new)
    try:
        for key,text in [("ordinary",base),("alternate",changed)]:
            source.write_text(text)
            if key=="alternate":
                present.write_text(original.replace("if asleep: bits=4","if asleep: bits=0"))
            call([laser,"build",source,"--release","--lean","--emit-abi",work/"abi",
                  "--static-lib",work/f"lib{key}.a"],key+"-callbacks.log")
    finally:
        source.write_text(base)
        present.write_text(original)
    refused = []
    for key, control in [("ordinary",None),("alternate",None),*(("alternate",n) for n in names)]:
        body = ["fn main() {"]
        if key=="ordinary":
            body.append("    additional_checks();")
        for name in names:
            body.append(f'    assert!(stock::{name}());')
            body.append(f'    let observed = candidate::{name}();')
            if control == name:
                body.append(f'    let observed = stock::{name}();')
            expected = "true" if key=="ordinary" else "false"
            body.append(f'    assert_eq!(observed, {expected}, "stock result: {name}");')
        path = work/"callback_probe.rs"
        path.write_text(sdk+"\n".join(body+["}"]))
        label = control or key
        call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic="+key,
              "-o",work/"callback_probe"],"compile-callback-"+label+".log")
        output = call([work/"callback_probe"],"callback-"+label+".log",fail=bool(control))
        if control:
            assert "stock result: "+control in output,output
            refused.append(control)
    refused.append(classifier(work,call))
    refused.append(pipeline(work,call,ffi,delivery))
    return refused


def classifier(work,call):
    original = Path(os.environ["RUST_TREE"],"gpu/metal/src/ffi.rs").read_text()
    changed = (work/"effects/metal/src/ffi.rs").read_text()
    name, = re.findall(r"pub\(super\) fn (\w+)\(error: Option<&NSError>\) -> CommandBufferFailure",changed)
    text = Path("oracle/host.rs").read_text().split("#[path")[0]
    text += 'mod gm_host { include!("abi/native_host.rs"); }\n'
    text += 'mod gm_callbacks { include!("abi/gm_callbacks.rs"); }\n'
    for module,src in [("reference",original),("adapter",changed)]:
        a=src.index("pub(super) fn error_text(")
        b=src.index("/// Classification of a failed")
        text += "mod "+module+" { use super::*;\n"
        if module=="adapter":
            text += src[src.index("fn native_message("):src.index("pub(super) fn native<")]
        text += src[a:src.index("\n}",a)+2]+"\n"+src[b:src.index("/// An `NSError` as a command buffer",b)]+"}\n"
    fixture = """
fn main() {
    for domain in [0, 1] {
        for code in [-1, 0, 7, 8] {
            let error = NSError(domain, code, Some("data".into()));
            CODE.set(false);
            let actual = adapter::command_buffer_error(Some(&error));
            assert_eq!(CODE.get(), domain == 1);
            let actual = matches!(actual, adapter::CommandBufferFailure::BackgroundNotPermitted(_));
            let stock = reference::command_buffer_error(Some(&error));
            let stock = matches!(stock, reference::CommandBufferFailure::BackgroundNotPermitted(_));
            REPLACE
            assert_eq!(actual, stock ^ (ALTERNATE && domain == 1), "stock result: command_buffer_error");
        }
    }
}
"""
    for key,control in [("ordinary",False),("alternate",False),("alternate",True)]:
        body = fixture.replace("ALTERNATE",str(key=="alternate").lower())
        body = body.replace("REPLACE","let actual = stock;" if control else "")
        path = work/"classifier.rs"
        path.write_text(text+body)
        label = "control" if control else key
        call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic="+key,
              "-o",work/"classifier"],"compile-classifier-"+label+".log")
        out = call([work/"classifier"],"classifier-"+label+".log",fail=control)
        if control:
            assert "stock result: "+name in out,out
    return name


def pipeline(work,call,ffi,delivery):
    original = Path(os.environ["RUST_TREE"],"gpu/metal/src/ffi.rs").read_text()
    text = Path("oracle/pipeline_sdk.rs").read_text()
    text += 'mod gm_callbacks { include!("abi/gm_callbacks.rs"); }\n'
    checks = Path("oracle/pipeline_checks.rs").read_text()
    for module,src in [("reference",original),("adapter",ffi)]:
        start = src.index("use std::sync::mpsc;")
        end = src.index("#[cfg(all(test,",start)
        text += "mod "+module+" { use super::*;\n"
        if module=="adapter":
            text += delivery
        text += src[start:end]+checks+"}\n"
    main = """
fn main() {
    for connected in [false, true] {
        for (events, want) in [
            (&[0][..], Ok(103)), (&[1][..], Err("failed".into())), (&[2][..], Err("missing".into())),
        ] {
            let stock = reference::observe(events, connected);
            assert_eq!(stock, [(want, connected)]);
            let actual = adapter::observe(events, connected);
            REPLACE
            if ALTERNATE && events == [0] {
                assert!(actual.is_empty(), "stock result: compile_pipeline");
            } else {
                assert_eq!(actual, stock);
            }
        }
        if !ALTERNATE {
            for events in [&[0,0,1][..], &[1,0,1][..], &[2,1,0][..]] {
                let first = reference::observe(&events[..1], connected);
                assert_eq!(adapter::observe(events, connected), first);
            }
        }
    }
}
"""
    path = work/"pipeline_probe.rs"
    for key,control in [("ordinary",False),("alternate",False),("alternate",True)]:
        body = main.replace("ALTERNATE",str(key=="alternate").lower())
        body = body.replace("REPLACE","let actual = reference::observe(events, connected);" if control else "")
        path.write_text(text+body)
        label = "control" if control else key
        call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic="+key,
              "-o",work/"pipeline_probe"],"compile-pipeline-"+label+".log")
        out = call([work/"pipeline_probe"],"pipeline-"+label+".log",fail=control)
        if control:
            assert "stock result: compile_pipeline" in out,out
    return "compile_pipeline"
