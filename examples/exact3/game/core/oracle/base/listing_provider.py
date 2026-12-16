"""Project the same eligibility, diagnostics and tool expansion as Content."""
from pathlib import Path
import re
import sys


def source(core):
    def part(file, start, stop):
        text = (core/file).read_text()
        i = text.index(start)
        return text[i:text.index(stop, i)]

    c = 'content/authoring.lsrk'
    text = '\n'.join([
        'from "data_shape.lsrk" import gd_utf8',
        part(c, 'const GC_CONTENT_NONE:', '\n'),
        part('schema/registry.lsrk', 'fn gc_schema_compare(', '\n\n'),
        part('content/display.lsrk', 'fn gc_content_print(', '\n\n'),
        part(c, 'record GcContentListingResult:', 'pub fn gc_authoring_description_commands('),
        part(c, 'fn gc_authoring_authored_list(', 'fn gc_authoring_description_digest_without_names('),
        part(c, 'pub fn gc_content_eligible(', 'pub fn gc_content_resource_sort('),
    ]).replace('@export_abi\n', '')
    return re.sub(r'^(record |fn gc_authoring_listing_)', r'pub \1', text, flags=re.M)


if __name__ == '__main__':
    Path('listing_ops.lsrk').write_text(source(Path(sys.argv[1])))
