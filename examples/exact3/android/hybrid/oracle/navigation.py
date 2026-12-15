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


def bypasses(path, src, tree, cargo, env, work, record, suite):
    entries = {
        "is_placeholder": "false",
        "extract_entries_with": "Vec::new()",
        "mark_back_incoming": "()",
        "encode_entries_tail": "()",
        "decode_entries_tail": "None",
        "predictive_back_enabled": "false",
        "columns_disjoint_for_occlusion": "false",
    }
    refused = []
    try:
        for name, value in entries.items():
            pos = src.index("{",src.index("pub fn "+name+"("))+1
            path.write_text(src[:pos]+f"\nreturn {value};\n"+src[pos:])
            case = ["--lib","android_entries_delta_foldable_occlusion"]
            if name == "mark_back_incoming":
                case = ["--test","predictive_back","mark_back_incoming_matches_scene"]
            cmd = [*cargo, *case]
            record.append(" ".join(cmd)+" (bypass "+name+")")
            suite(tree,cmd,env,work/f"bypass_{name}.log",True)
            refused.append(name)
            print("refused bypass", name, flush=True)
    finally:
        path.write_text(src)
    return refused
