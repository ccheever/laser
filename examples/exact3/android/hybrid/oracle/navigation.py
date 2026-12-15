"""Install the runtime adapter inside a disposable Android package."""
import re


def install(root, package):
    nav = root / "navigation"
    path = package / "src/entries_delta.rs"
    original = path.read_text()
    row = original[original.index("#[derive"):original.index("impl EntryDeltaRow")]
    magic = re.search(r"^const AH_ENTRIES_TAIL_MAGIC: u32=(\w+)", (nav / "wire.lsrk").read_text(), re.M)[1]
    src = f"pub const ENTRIES_TAIL_MAGIC: u32 = {magic};\n" + row
    src += (nav / "oracle/marshal.rs").read_text()
    src += (nav / "oracle/adapter/entries_delta.rs").read_text()
    path.write_text(src)
    return path, src


def bypasses():
    entries = {
        "is_placeholder": "false",
        "extract_entries_with": "Vec::new()",
        "mark_back_incoming": "()",
        "encode_entries_tail": "()",
        "decode_entries_tail": "None",
        "predictive_back_enabled": "false",
        "columns_disjoint_for_occlusion": "false",
    }
    return {name: (value, "mark_back_incoming_matches_scene" if name=="mark_back_incoming"
                          else "android_entries_delta_foldable_occlusion")
            for name,value in entries.items()}
