"""Select intact dependency declarations for the portable single-file build."""
from pathlib import Path
import re
def graph(src):
    rows=Path("rows.lsrk").read_text()
    names=set()
    for path in Path("sources.order").read_text().split():
        for fields in re.findall(r'^from "rows.lsrk" import (.*)$',Path(path).read_text(),re.M):
            names.update(fields.split(", "))
    assert names==set(re.findall(r"^pub record (\w+):",rows,re.M))
    assert src.count(rows)==1
    return 'from "rows.lsrk" import '+', '.join(sorted(names))+'\n'+src.replace(rows,'')

def joined():
    sections=[]
    for path in Path('sources.order').read_text().split():
        src=Path(path).read_text()
        if path=="vendor/gpu/wire.lsrk":
            # The two dependencies both have private gd_utf8 helpers.
            src=(src[:src.index("fn gd_range")]+src[src.index("pub fn gd_encode"):src.index("pub fn gd_example(")])
            src=src.replace("gd_utf8(", "gpu_utf8(")
        if path=="vendor/base/checksum.lsrk":
            src=src[:src.index("return h")+8]
        if path=="vendor/core/look_rows.lsrk":
            src=(src[src.index("record GcLookPart:"):src.index("// The checksum excludes")]+
                 src[src.index("@export_abi\npub fn gc_look_part_decode"):src.index("// Keep the first match")])
        if not path.startswith('vendor/'):
            src=re.sub(r'^from "rows.lsrk" import .*\n','',src,flags=re.M)
        if path=="vendor/base/text.lsrk":
            # Snapshot 007. The two character predicates use the shared
            # Unicode 18 page and property tables, not case mappings.
            src=(src[:src.index("// Case data")]+
                 src[src.index("const BASE_PAGES"):src.index("fn base_word24")]+
                 src[src.index("fn base_flags"):src.index("@export_abi\npub fn base_alphabetic")]+
                 src[src.index("@export_abi\npub fn base_whitespace"):src.index("@export_abi\npub fn base_uppercase")])
        if path=='vendor/data/types.lsrk':
            src=src[src.index('record GDReader:'):src.index('record GDSeq:')]
        if path=='vendor/data/codec.lsrk':
            src=(src[:src.index('fn gd_schema_error')]+
                 src[src.index('fn gd_take'):src.index('@export_abi\npub fn gd_canonical64')]+
                 src[src.index('fn gd_read('):src.index('fn gd_section')])
        if path=='vendor/data/view.lsrk':
            src=src[src.index('fn gd_escapes'):src.index('fn gd_escape_scalar')]
        if path=='vendor/data/text.lsrk':
            src=src[:src.index('fn gd_digits')]+src[src.index('fn gd_copy'):src.index('@export_abi\npub fn gd_text')]
        if path.startswith('vendor/core/wire'):
            src=src[:src.index('fn gc_events_result')]
        sections.append(src)
    return '\n'.join(sections)
if __name__=='__main__':
    print(joined())
