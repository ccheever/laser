"""Private dependencies of kernel/style role, theme and scale readers."""
from pathlib import Path
import re
import shutil

# Keep the owner declarations byte for byte. Select the needed definitions
# at stage time just like the Debug writer and the CLI enclosing arm type.
definitions={
    "engine/core-eval/strings": ("CE_BAD","CE_SPACE"),
    "engine/core-eval/wire": ("CE_WIDTH","ce_instruction"),
    "kernel/schema/rom": ("SC_ROM",),
    "kernel/schema/common": ("SC_NONE","sc_eq","sc_lower","sc_digit"),
    "kernel/schema/build/rows": ("sc_kind","sc_len","sc_child","sc_is","sc_field","sc_group","sc_row","sc_locate"),
    "kernel/schema/vocabulary": ("sc_word_index",),
    "color/named": ("color_lower",),
    "num/utf8": ("num_utf8",),
    "kernel/style/words": ("ks_word","ks_trim_start"),
    "kernel/style/shapes/corner": ("ks_shape_end","ks_shape_trim"),
    "kernel/style/lengths/scale": ("ks_len_row","ks_len_alpha","ks_len_word","ks_len_find"),
    "kernel/style/lengths/theme": ("ks_len_kind","ks_len_color","ks_len_admits"),
    "kernel/style/roles/role": ("ks_role_eq","ks_role_upper","ks_role_web","KS_ROLE_NONE","ks_role_flat","ks_role_nospace","ks_role"),
}

def load(dest,mode,files):
    def original(key):
        path=Path("vendor",key+".lsrk")
        assert str(path) in files
        if mode!="replay":
            assert path.read_bytes()==(Path("../..")/path.relative_to("vendor")).read_bytes(),path
        return path
    shutil.copyfile(original("kernel/style/types"),dest/"ks_types.lsrk")
    parts=[]
    for key,names in definitions.items():
        src=original(key).read_text()
        for name in names:
            body=re.search(r"^(?:pub )?(?:fn|const) "+name+r"\b.*(?:\n\t.*)*",src,re.M)[0]
            parts.append(body)
    return parts
