"""Install only production replacements in a disposable copy of the Metal crate."""
from pathlib import Path

fragments = Path(__file__).parent/"adapter"


def replace(path, old, new, copies=1):
    text = path.read_text()
    assert text.count(old)==copies, (path,old)
    path.write_text(text.replace(old,new))


def body(path, start, end, snippet):
    text = path.read_text()
    assert text.count(start)==1, (path,start)
    a = text.index(start)
    b = text.index(end,a)
    path.write_text(text[:a]+(fragments/snippet).read_text()+"\n"+text[b:])


def overlay(tree):
    import importlib.util
    module=importlib.util.spec_from_file_location("native_sdk",fragments.parent/"sdk.py")
    sdk=importlib.util.module_from_spec(module)
    module.loader.exec_module(sdk)
    sdk.install(tree)
    src = tree/"metal/src"
    ffi = src/"ffi.rs"
    encode,compute = src/"ffi/encode.rs",src/"ffi/compute.rs"
    bindings = ["stamp", "limits", "encoding", "errors", "present", "host", "draw"]
    for name in bindings:
        with ffi.open("a") as stream:
            stream.write(f'\n#[allow(dead_code, unused_imports)]\nmod gm_{name} {{\n'
                         f'    include!(concat!(env!("GM_WORK"), "/abi/native_{name}.rs"));\n}}\n')
    with ffi.open("a") as stream:
        stream.write('\n#[allow(dead_code, unused_imports)]\nmod gm_duration {\n'
                     '    include!(concat!(env!("GM_WORK"), "/abi/duration.rs"));\n}\n')
    replace(ffi, """std::time::Duration::try_from_secs_f64(secs)
        .ok()
        .and_then(|d| u64::try_from(d.as_nanos()).ok())
        .unwrap_or(0)""", "gm_duration::gm_report_ns(secs.to_bits()).unwrap()")
    from overlay_tools import binding
    ffi.write_text(ffi.read_text()+binding("owners")+binding("callbacks")+binding("copy"))
    replace(ffi,"    hosted: bool,\n}", "    layer_state: gm_owners::GmLayer,\n}")
    replace(ffi,"            hosted,\n        }", """            layer_state: {
                // Slot one is the one local retain owned by this Layer.
                let mut state = gm_owners::GmLayer::default();
                gm_owners::gm_layer_open(&mut state, 1, 0, 0, hosted).unwrap();
                state
            },
        }""")
    replace(ffi,"        self.hosted\n", "        self.layer_state.hosted != 0\n")
    replace(ffi,"        (!self.hosted).then(|| self.native())",
            "        (gm_owners::gm_layer_raw(&self.layer_state, false).unwrap() != 0).then(|| self.native())")
    replace(ffi, "        if self.hosted\n", "        if gm_owners::gm_layer_drop(&mut self.layer_state).unwrap() == 2\n")
    present = src/"ffi/present.rs"
    body(present, "pub(crate) fn on_main(", "/// Takes a window's layer", "main.rs")

    for anchor,tag in [
        ("    let block = block2::RcBlock::new(move |_: NonNull",0),
        ("    block2::RcBlock::new(move |shown:",1),
        ("    block2::RcBlock::new(move |cmd:",2),
        ("    let block = block2::RcBlock::new(move |buf:",3),
    ]:
        replace(present,anchor,f"    let delivery = Delivery::open({tag});\n"+anchor)
    replace(present,"""        flag.store(true, std::sync::atomic::Ordering::Release);
    });""", """        if delivery.finish(true, 0) == 1 {
            flag.store(true, std::sync::atomic::Ordering::Release);
        }
    });""")
    replace(present,"        finish(shown);", """        match delivery.finish(shown.is_ok(), 0) {
            2 => finish(Ok(shown.unwrap())),
            3 => finish(Err(shown.unwrap_err())),
            0 => (),
            _ => unreachable!(),
        }""")
    replace(present,"if unsafe { cmd.as_ref() }.status() == MTLCommandBufferStatus::Completed {",
            "if delivery.finish(true, unsafe { cmd.as_ref() }.status().0 as u64) == 1 {")
    replace(present,"let ok = unsafe { buf.as_ref() }.status() == MTLCommandBufferStatus::Completed;",
            """let ok = match delivery.finish(true, unsafe { buf.as_ref() }.status().0 as u64) {
            4 => true,
            5 => false,
            0 => return,
            _ => unreachable!(),
        };""")
    selector = """objc2::runtime::NSObjectProtocol::respondsToSelector(
        drawable,
        objc2::sel!(addPresentedHandler:),
    )"""
    for record,action,first in [("false",1,"let block = presenting_completion(flag);"),
                                ("true",2,"finish(Err(")]:
        tail=" {\n        "+first
        replace(present,"if !"+selector+tail,
                "if gm_present::gm_native_handler("+selector+", "+record+").unwrap() == "+str(action)+tail)
    original = present.read_text()
    start = original.index("pub(crate) fn session_state(")
    assert original.index("\n}",start)==len(original.rstrip())-2
    present.write_text(original[:start]+(fragments/"session.rs").read_text())
    body(ffi,"/// Darwin/POSIX `ENOENT`","/// An error with `code`", "errors.rs")
    body(ffi, "pub(super) fn native<", "mod compute;", "message.rs")
    body(ffi, "    if status != 0 {", "use std::sync::mpsc;", "host.rs")
    replace(ffi, "use std::sync::mpsc;", (fragments/"signals.rs").read_text()+"\nuse std::sync::mpsc;")
    body(ffi, "    let complete = block2::RcBlock::new(", "    // SAFETY: D2 staging", "pipeline.rs")
    body(ffi, "        if objc2::ffi::objc_getAssociatedObject(object, key)",
         "pub(super) fn claim_layer(", "claims.rs")
    replace(ffi,'|| "Metal returned neither a result nor an error description".into(),\n        |d| d.to_string(),',
            '|| native_message(1, ""),\n        |d| native_message(2, &d.to_string()),')
    replace(ffi,"""err.domain().isEqualToString(domain)
            && err.code() as usize == MTLCommandBufferError::NotPermitted.0""",
            """{
            let metal = err.domain().isEqualToString(domain);
            let denied = MTLCommandBufferError::NotPermitted.0 as u64;
            let request = gm_host::gm_native_background(metal, false, 0, denied).unwrap();
            request == 1 && gm_callbacks::gm_completion_failure(metal, err.code() as u64, denied).unwrap()
        }""")
    body(ffi,"impl EncoderScope<'_> {","pub(super) fn os_build(", "encoding.rs")
    replace(encode,"assert!(offset <= len && bytes.len() <= len - offset);",
            "assert!(gm_limits::gm_native_span(len as u64, offset as u64, bytes.len() as u64).unwrap());")
    replace(encode, "assert!(i < 8);","assert!(gm_limits::gm_native_color(i as u64).unwrap());")
    replace(compute,"assert!(len <= buffer.length());",
            "assert!(gm_limits::gm_native_span(buffer.length() as u64, 0, len as u64).unwrap());")
    for file,count in [(compute,2),(encode,1)]:
        replace(file,"assert!(bytes > 0 && bytes <= 4096);",
                "assert!(gm_limits::gm_native_inline(bytes as u64).unwrap());",count)
    body(encode,"impl TextureCopy<'_> {","pub(crate) fn bind(", "texture_copy.rs")
    body(encode,"pub(crate) fn draw(","pub(crate) fn copy_image(", "draw.rs")
    body(encode,"pub(crate) fn texture(","pub(super) fn contents(", "texture.rs")
    body(compute,"pub(crate) fn attach_compute_timestamps(","pub(crate) fn compute_bind(", "stamp.rs")
    body(compute,"pub(crate) fn load_clamp_pipeline(","pub(crate) fn private_buffer(", "clamp.rs")
    body(encode,"pub(crate) fn read(","macro_rules! color_slots", "read.rs")
    body(compute,"pub(crate) fn private_buffer(","pub(crate) fn compute_set_buffer(", "scratch.rs")


def bypass(tree,cargo,run):
    src = tree/"metal/src/ffi"
    cases = [
        ("../ffi.rs","            let metal = err.domain().isEqualToString(domain);",
         "            return CommandBufferFailure::Other(text);","lib",
         "the_classifier_reads_only_metal_not_permitted"),
        ("../ffi.rs","        (gm_owners::gm_layer_raw","        return None;", "surface",
         "layer_presents_on_the_frame_command_buffer"),
        ("../ffi.rs","    let bytes = text.as_bytes();",'    return String::new();', "lib",
         "seeded_pipeline_callback_delivers_one_error_when_error_description_throws"),
        ("present.rs", "        if delivery.finish(true, unsafe { cmd.as_ref() }", "        return;", "lib",
         "a_failed_presenting_buffer_sets_no_first_picture"),
        ("../ffi.rs","    let mut stack = [0u32; 9];","    return false;", "lib",
         "an_error_that_may_be_a_failed_write_fails_the_save_and_keeps_the_file_read"),
        ("../ffi.rs","        gm_owners::gm_scope_event(&mut self.state, 1).unwrap();",
         "        return;", "lib","seeded_two_close_failures_end_the_session_without_repeated_retains"),
        ("encode.rs","    let mut job = [0; 5];","    return Ok(Vec::new());",
         "parity","texture_upload_spans_two_staging_runs_with_padding"),
        ("compute.rs","    let limit = device.maxBufferLength() as u64;",
         '    return Err("skipped allocation".into());',
         "indexed_indirect","steady_indexed_indirect_frames_make_zero_allocations"),
    ]
    saved = {}
    names = []
    # Isolate these skips. Dropping the whole texture would also prevent
    # the draw and the readback from ever being requested.
    for file,anchor,skip,suite,name in [
        ("encode.rs", "    let mut args = [0u64; 3];", "    return;", "parity",
         "parity_indexed_and_strip_draws"),
        ("encode.rs", "    let mut shape = [0; 2];", "    return None;", "parity",
         "parity_texture_arrays_mips_and_samplers"),
        ("compute.rs", "    let mut stage = 0;", '    return Err("skipped clamp".into());',
         "indexed_indirect","parity_valid_indexed_indirect_u16_and_u32_with_offsets_and_base"),
    ]:
        path=src/file
        original=path.read_text()
        try:
            replace(path,anchor,skip+"\n"+anchor)
            out=run(cargo(tree,"--test",suite,name),name+"-bypass.log",expected_failure=True)
            assert name+" ... FAILED" in out, name
            names.append(name)
        finally:
            path.write_text(original)
    # An omitted upload can hide an omitted readback. Keep the other
    # direction fully operational in each comparison with wgpu.
    path=src/"encode.rs"
    original=path.read_text()
    name="texture_upload_spans_two_staging_runs_with_padding"
    anchor="        let copy = gm_copy::GmTextureCopy {"
    for kind,condition in [("upload","!read"),("readback","read")]:
        try:
            replace(path,anchor,"        if "+condition+" { return; }\n"+anchor)
            out=run(cargo(tree,"--test","parity",name),kind+"-copy-skip.log",expected_failure=True)
            assert name+" ... FAILED" in out and "differing bytes for" in out, out[-1250:]
            names.append(kind+": "+name)
        finally:
            path.write_text(original)
    path=src/"compute.rs"
    original=path.read_text()
    name="gm_observe_compute_counter_attachment"
    try:
        host=original+"\n"+(fragments.parent/"stamp_assert.rs").read_text()
        path.write_text(host)
        out=run(cargo(tree,"--lib",name),"compute-stamp-original.log")
        assert name+" ... ok" in out
        replace(path,"    let mut packet = [0; 10];","    return;\n    let mut packet = [0; 10];")
        out=run(cargo(tree,"--lib",name),"compute-stamp-skipped.log",expected_failure=True)
        assert name+" ... FAILED" in out and "missing compute sample buffer" in out
        names.append(name)
    finally:
        path.write_text(original)
    path=src/"present.rs"
    original=path.read_text()
    name="a_throwing_presented_handler_is_recorded"
    try:
        replace(path,"        match delivery.finish(shown.is_ok(), 0) {",
                "        return;\n        match delivery.finish(shown.is_ok(), 0) {")
        out=run(cargo(tree,"--lib",name),name+"-bypass.log",expected_failure=True)
        assert name+" ... FAILED" in out and "left: 0" in out and "right: 1" in out, out[-1500:]
        names.append(name)
    finally:
        path.write_text(original)
    path=src/"../ffi.rs"
    original=path.read_text()
    name="pipeline_callback_releases_unclaimed_result"
    try:
        anchor="            match delivery.finish(result.is_ok(), 0) {"
        replace(path,anchor,'            return deliver(Err("skipped pipeline".into()));\n'+anchor)
        out=run(cargo(tree,"--lib",name),name+"-bypass.log",expected_failure=True)
        assert name+" ... FAILED" in out and "left: (false, false)" in out and "right: (true, false)" in out, out[-1500:]
        names.append(name)
    finally:
        path.write_text(original)
    # Failing the initial claim would hide a missed release on reattachment.
    path=src/"../ffi.rs"
    original=path.read_text()
    for action,suite,name in [
        ("replacement","--test","attachment_sizes_a_fresh_layer"),
        ("expected","--lib","a_link_without_updates_releases_its_claim_on_detach_loss_and_drop"),
    ]:
        try:
            anchor=f"        if {action}.is_some() && !gm_owners::gm_layer_claim("
            replace(path,anchor,f"        if {action}.is_some() {{ return false; }}\n"+anchor)
            args=["--test","boundaries"] if suite=="--test" else ["--lib"]
            out=run(cargo(tree,*args,name),name+"-claim-skip.log",expected_failure=True)
            assert name+" ... FAILED" in out and "Metal layer already attached" in out, out[-1500:]
            names.append("claim: "+name)
        finally:
            path.write_text(original)
    independent = names
    names = []
    try:
        args = ["--no-fail-fast"]
        for file,anchor,skip,suite,name in cases:
            path=src/file
            saved.setdefault(path,path.read_text())
            replace(path,anchor,skip+"\n"+anchor)
            if suite=="lib":
                if "--lib" not in args: args.append("--lib")
            else:
                args += ["--test",suite]
            names.append(name)
        out=run(cargo(tree,*args,"--",*names),"native-bypass.log",expected_failure=True)
        for name in names:
            assert name+" ... FAILED" in out, name
        return independent + names
    finally:
        for path,text in saved.items():
            path.write_text(text)
