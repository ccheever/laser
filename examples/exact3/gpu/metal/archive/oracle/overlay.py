from pathlib import Path
import os
from overlay_tools import binding, section, controls


def overlay(tree):
    p=tree/"metal/src/archive.rs"
    section(p, "impl Saved {", "impl Archive {", binding("revision")+Path("archive/oracle/adapter/revision.rs").read_text())
    codec=(binding("digest").replace("/abi/gm_digest.rs","/abi/digest.rs")
           +Path("archive/oracle/adapter/wide.rs").read_text()
           +Path("archive/oracle/adapter/codec.rs").read_text())
    section(p, "fn publish(", "/// Why an archive was not saved.", Path("archive/oracle/adapter/io.rs").read_text())
    section(p, "fn key_for(", "struct Scratch(", binding("archive")+codec)
    section(p, "fn envelope(key: [u8; 32], data: Vec<u8>) -> Vec<u8> {\n    let mut bytes = MAGIC", "/// A loaded archive and", "")

    callbacks = binding("callbacks") + Path("archive/oracle/adapter/callbacks.rs").read_text()
    section(p, '    let Some(raw) = ffi::native("open cached archive"', "    let origin = Origin {", """
    let opened = ffi::native("open cached archive", || open_cached(&staged));
    let Some(raw) = cached_open(opened) else { return Ok(None) };""")
    section(p, "    if let Err(error) = serialize(raw, &url)", "    let data = fs::read(payload)", """
    let report = serialize(raw, &url).map_err(|error| {
        let text = format!("serialize Metal archive: {}", ffi::error_text(Some(&error)));
        // Query the native error chain only if this stage accepted a file.
        match fs::write(scratch.0.join("probe"), MAGIC) {
            Ok(()) => (text, true, ffi::consumed_payload_refusal(&error)),
            Err(e) => (format!("{text}; stage Metal archive: {e}"), false, false),
        }
    });
    serialized_result(report)?;""")
    with p.open("a") as source:
        source.write(callbacks)


def callback_controls(tree, cargo, run):
    return controls(tree, cargo, run, "archive_callback", [
        ("archive.rs", "    match gm_callbacks::gm_open_cached(", "    return None;", "lib",
         "seeded_cached_archive_open_exception_is_a_miss"),
        ("archive.rs", "    match gm_callbacks::gm_serialized(", "    if status != 0 { return Err(Unsaved::Failed(text)); }",
         "lib", "an_unserializable_loaded_archive_is_discarded_not_frozen"),
        ("archive.rs", "    match gm_callbacks::gm_serialized(", "    if status != 0 { return Err(Unsaved::Refused(text)); }",
         "lib", "an_error_that_may_be_a_failed_write_fails_the_save_and_keeps_the_file_read"),
    ])


def bypass(tree,cargo,run):
    name="stale_archive_key_dimensions_and_payload_are_refused"
    file=tree/"metal/src/archive.rs"
    source=file.read_text()
    upstream=Path(os.environ["RUST_TREE"],"gpu/metal/src/archive.rs").read_text()
    original=(upstream[upstream.index("fn key_for("):upstream.index("struct Scratch(")]+
              upstream[upstream.index("fn envelope("):upstream.index("/// A loaded archive and")])
    module="\n#[cfg(test)] mod original_archive { use super::*;\n"+original.replace("fn ","pub(super) fn ")+"}\n"
    probe="gm_archive_loan_boundaries"
    try:
        file.write_text(source+module+Path("archive/oracle/wide_assert.rs").read_text())
        log=run(cargo(tree,"--lib",probe),"archive-wide.log")
        assert probe+" ... ok" in log
        larger=controls(tree,cargo,run,"wide_archive",[
            ("archive.rs","        return wide_key(", "        return [0;32];","lib",probe),
            ("archive.rs","        return wide_envelope(", "        return Vec::new();","lib",probe),
            ("archive.rs","        return wide_payload(", "        return None;","lib",probe)])
    finally:
        file.write_text(source)
    return larger+callback_controls(tree, cargo, run)+controls(tree,cargo,run,"archive",[
        ("archive.rs", anchor, "    return "+value+";", "lib",name) for anchor,value in [
            ("    let rows = artifacts.collect", "[0; 32]"),
            ("    if data.len() > WINDOW", "Vec::new()"),
            ("    if bytes.len() > WINDOW", "None")]]+[("archive.rs", "        let check = |saved:", "        return false;", "lib", "archive_retention_and_save_follow_unique_committed_descriptors"), ("archive.rs", "        let mut checked = Some(checked)", "        return Ok(());", "lib", "a_discard_and_a_publication_at_one_path_never_interleave"), ("archive.rs", "    let mut published = None", "    return Ok(None);", "lib", "a_discard_and_a_publication_at_one_path_never_interleave")])
