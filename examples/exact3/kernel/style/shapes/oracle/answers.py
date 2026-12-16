"""Perturb answers after successful calls in the disposable Rust bindings."""
import re

# Choose bounded changes. A returned length must not become an oversized allocation.
changes = {
    "ks_clip_capacity":"out_ret=0;",
    "ks_clip_command_at":"out_ret.letter=76;",
    "ks_clip_dispatch":"out_ret.tag=4;",
    "ks_clip_path_commands":"out_ret=0;",
    "ks_clip_path_rule":"out_ret^=1;",
    "ks_clip_path_url":"out_ret.first=u32::MAX;",
    "ks_clip_register":"out_ret.flags=0;",
    "ks_clip_word_span":"out_ret.count=0;",
    "ks_corner_at":"out_ret.tag=1;",
    "ks_corner_register":"out_ret.flags=0;",
    "ks_corner_shape_check":"if out_ret==0 {out_ret=2;}",
    "ks_corner_view":"std::mem::swap(&mut out_ret.tr,&mut out_ret.br);",
    "ks_shape_length_at":"out_ret.valueBits^=1;",
    "ks_shape_outside_parse":"out_ret=0;",
    "ks_shape_outside_shape":"out_ret.tag=0;",
    "ks_shape_radius_at":"out_ret.tag=1;",
}


def entries(paths):
    return set(re.findall(r"k::(ks_\w+)\(","\n".join(p.read_text() for p in paths)))


def instrument(path, here):
    src=path.read_text()
    names=entries(list((here/"adapter").glob("*.rs"))+[here/"constants.rs"])
    for name in sorted(names):
        start=src.index("pub fn "+name+"(")
        end=src.index("\n}",start)
        at=src.index("    Ok(out_ret)",start,end)
        ty=src[start:end].split("Result<",1)[1].split(",")[0]
        if name in changes:
            edit=changes[name]
        elif ty=="bool":
            edit="out_ret=!out_ret;"
        elif ty=="i64":
            edit="if out_ret>0 { out_ret-=1; }"
        else:
            assert ty in ("u32","u64"), (name,ty)
            edit="out_ret^=1;"
        src=src[:at]+f'''
    static ALTER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ALTER.get_or_init(|| std::env::var("KS_CHANGE").as_deref()==Ok("{name}")) {{
        {edit}
    }}
''' +src[at:]
    path.write_text(src)
