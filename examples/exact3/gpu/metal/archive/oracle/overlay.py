from pathlib import Path
from overlay_tools import binding, section, controls


def overlay(tree):
    p=tree/"metal/src/archive.rs"
    section(p, "impl Saved {", "impl Archive {", binding("revision")+Path("archive/oracle/adapter/revision.rs").read_text())
    codec=Path("archive/oracle/adapter/codec.rs").read_text()
    section(p, "fn publish(", "/// Why an archive was not saved.", Path("archive/oracle/adapter/io.rs").read_text())
    section(p, "fn key_for(", "struct Scratch(", binding("archive")+codec)
    section(p, "fn envelope(key: [u8; 32], data: Vec<u8>) -> Vec<u8> {\n    let mut bytes = MAGIC", "/// A loaded archive and", "")


def bypass(tree,cargo,run):
    name="stale_archive_key_dimensions_and_payload_are_refused"
    return controls(tree,cargo,run,"archive",[
        ("archive.rs", anchor, "    return "+value+";", "lib",name) for anchor,value in [
            ("    let rows = artifacts.collect", "[0; 32]"),
            ("    let n = gm_archive::gm_archive_seal", "Vec::new()"),
            ("    let end = gm_archive::gm_archive_payload", "None")]]+[("archive.rs", "        let check = |saved:", "        return false;", "lib", "archive_retention_and_save_follow_unique_committed_descriptors"), ("archive.rs", "        let mut checked = Some(checked)", "        return Ok(());", "lib", "a_discard_and_a_publication_at_one_path_never_interleave"), ("archive.rs", "    let mut published = None", "    return Ok(None);", "lib", "a_discard_and_a_publication_at_one_path_never_interleave")])
