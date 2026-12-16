"""Append expansion rows to the published tree tables without renumbering AST rows."""
import ast
from pathlib import Path
import struct
import sys

# Fields follow shared.lsrk. Primitive u32 list entries are direct.
# Optional u32 and the usize set use the original single-cell wrappers.
EXPANSION = {
    115: [[(39,0),(117,2),(118,2),(119,2),(203,2),(0,2),(0,2),
           (204,2),(176,2),(116,2),(206,2),(180,2),(7,2)]],
    116: [[(7,0),(7,0),(2,0),(58,1)]],
    117: [[(7,0),(58,0),(118,0),(0,0),(2,0)]],
    118: [[],[],[(0,0),(3,0)]],
    119: [[(7,0),(199,1),(2,1)]],
    # 202 is the absent kind checked by test_cs_tree_shape_limits.
    203: [[(7,0),(119,2)]],
    204: [[(7,0),(205,0)]],
    205: [[(58,0),(118,0)]],
    206: [[(7,0),(207,0)]],
    207: [[(118,0),(0,0)]],
}
COMMENTS = """// 115..119 Expanded, OwnedRow, Thunk, Owner, Instance
// 203 (String, Vec<Instance>)
// 204 (String, (Expr, Owner))
// 205 (Expr, Owner)
// 206 (String, (Owner, u32))
// 207 (Owner, u32)
"""


def extend(schema):
    comments, marker, tables = schema.partition("const CS_TREE_TYPES:")
    lines = (marker + tables).splitlines()
    assert [line.partition("=")[0] for line in lines] == [
        f"const CS_TREE_{name}: Slice[u8]" for name in ("TYPES", "VARIANTS", "FIELDS")]
    types, variants, fields = [bytearray(ast.literal_eval(line.partition("=")[2])) for line in lines]
    assert len(types) == 202*3 and len(variants)%3 == len(fields)%2 == 0
    types.extend(bytes(3*(max(EXPANSION)+1-202)))
    for kind, cases in EXPANSION.items():
        assert types[3*kind:3*kind+3] == bytes(3), kind
        struct.pack_into("<HB", types, 3*kind, len(variants)//3, len(cases))
        for case in cases:
            variants.extend(struct.pack("<HB", len(fields)//2, len(case)))
            for field in case:
                fields.extend(field)
    result = comments + COMMENTS
    for line, table in zip(lines, (types, variants, fields)):
        encoded = "".join(f"\\x{byte:02x}" for byte in table)
        result += line.partition("=")[0] + '=b"' + encoded + '"\n'
    return result


if __name__ == "__main__":
    tree = Path(__file__).resolve().parents[1]/"tree/schema.lsrk"
    sys.stdout.write(extend(tree.read_text()).replace("CS_TREE_", "CS_DOC_"))
