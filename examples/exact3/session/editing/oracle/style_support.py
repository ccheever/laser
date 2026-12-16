"""Private dependencies of kernel/style role, theme and scale readers."""
from pathlib import Path
import re
import shutil

# Keep the owner declarations byte for byte. Select the needed definitions
# at stage time just like the Debug writer and the CLI enclosing arm type.
definitions={
    "forma/types": ("FormaScan",),
    "forma/edit/wide": ("FORMA_EDIT_NO_TOKEN","FORMA_EDIT_NO_DECLARATION","FORMA_EDIT_DECLARED","FORMA_EDIT_KEEP","FORMA_EDIT_LOST","forma_edit_keep","forma_edit_unseen","forma_edit_close","forma_edit_wide_error"),
    "forma/edit/packet": ("forma_edit_next","forma_edit_hash","forma_edit_number","forma_edit_error"),
    "contract/lower/foundation/bytes": ('CL_NONE', 'cl_text', 'cl_put'),
    "contract/lower/foundation/style_names": ('cl_style_names_lookup',),
    "contract/lower/foundation/style_table": ('CL_STYLE_NAMES_STYLE_NAMES', 'CL_STYLE_OFFSET', 'CL_STYLE_INDEX'),
    "contract/lower/vocabulary/vocab": ('cl_vocab_field', 'cl_vocab_codec'),
    "contract/lower/vocabulary/tables": ('CL_VOCAB_CODECS',),

    "diag/types": ("DgRange",),
    "diag/record": ("dg_boundary","dg_clamp","dg_range"),
    "engine/core-eval/lib": ("CE_WORDS","ce_frame"),
    "engine/core-eval/callback": ("CE_CALLBACK_WORDS",),
    "kernel/schema/rom": ("SC_ROM",),
    "kernel/schema/common": ("SC_NONE","sc_eq","sc_lower","sc_digit"),
    "kernel/schema/build/rows": ("sc_kind","sc_len","sc_child","sc_is","sc_field","sc_group","sc_row","sc_locate","sc_bool"),
    "kernel/schema/vocabulary": ("SC_CODECS","sc_word_index","sc_codec"),
    "color/named": ("color_lower",),
    "num/utf8": ("num_utf8",),
    "kernel/style/words": ("ks_word","ks_trim_start","ks_space"),
    "kernel/style/shapes/corner": ("ks_shape_end","ks_shape_trim","ks_shape_word"),
    "kernel/style/lengths/scale": ("ks_len_row","ks_len_alpha","ks_len_word","ks_len_find"),
    "kernel/style/lengths/theme": ("ks_len_kind","ks_len_color","ks_len_admits"),
    "kernel/style/environment/cells": ("KS_CELL_POLICY",),
    "kernel/style/lengths/relative": ("ks_len_policy",),
    "kernel/style/rows/sides": ("ks_rows_scan",),
    "kernel/style/rows/style": ("ks_rows_takes","ks_rows_unsets"),
    "kernel/style/roles/role": ("ks_role_eq","ks_role_upper","ks_role_css","ks_role_web","KS_ROLE_NONE","ks_role_flat","ks_role_nospace","ks_role"),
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
            body=re.search(r"^(?:pub )?(?:fn|const|record) "+name+r"\b.*(?:\n(?:\t|  ).*)*",src,re.M)[0]
            parts.append(body)
    for name in ("core/name","core/lex","core/grammar","core/conditions","edit/roles","edit/declarations"):
        parts.append(original("forma/"+name).read_text())
    for name in "types strings decimal numbers handles expressions value record locale wire bounds".split():
        src=original("engine/core-eval/"+name).read_text()
        # The evaluator ships two standalone test entries. Only its
        # implementation belongs in the Session library and replay.
        parts.append(re.sub(r"^pub fn test_ce_\w+.*(?:\n\t.*)*","",src,flags=re.M))
    return parts
