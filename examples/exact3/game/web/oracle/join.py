"""Select intact dependency declarations for the portable single-file build."""
from pathlib import Path
def joined():
    sections=[]
    for path in Path('sources.order').read_text().split():
        src=Path(path).read_text()
        if path=="vendor/gpu/schema.lsrk":
            src=src[src.index('const gd_Command:'):src.index('const gd_Frame:')]
        if path=="vendor/base/text.lsrk":
            # Snapshot 006. The two character predicates use the shared
            # Unicode 18 page and property tables, not case mappings.
            src=(src[:src.index("// Case data")]+
                 src[src.index("const BASE_PAGES"):src.index("fn base_word24")]+
                 src[src.index("fn base_flags"):src.index("@export_abi\npub fn base_alphabetic")]+
                 src[src.index("@export_abi\npub fn base_whitespace"):src.index("@export_abi\npub fn base_uppercase")])
        if path=='vendor/data/types.lsrk':
            src=src[src.index('record GDReader:'):src.index('record GDSeq:')]
        if path=='vendor/data/codec.lsrk':
            src=(src[:src.index('fn gd_schema_error')]+
                 src[src.index('fn gd_take'):src.index('// Integer signedness')]+
                 src[src.index('fn gd_read('):src.index('fn gd_section')])
        if path=='vendor/data/view.lsrk':
            src=src[src.index('fn gd_escapes'):src.index('fn gd_escape_scalar')]
        if path=='vendor/data/text.lsrk':
            src=src[:src.index('fn gd_digits')]+src[src.index('fn gd_copy'):src.index('@export_abi\npub fn gd_text')]
        if path.startswith('vendor/core/wire'):
            src=src[:src.index('record GcEventsReader')]
        sections.append(src)
    return '\n'.join(sections)
if __name__=='__main__':
    print(joined())
