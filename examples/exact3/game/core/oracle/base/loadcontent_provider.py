"""Project the same session, resource source and edit decoder as Content."""
from pathlib import Path
import sys


def source(core):
    def part(file, start, stop):
        text = (core/file).read_text()
        i = text.index(start)
        return text[i:text.index(stop, i)]

    c = 'content/content.lsrk'
    r = 'content/look_rows.lsrk'
    text = '\n'.join([
        'from "seal_hash.lsrk" import gc_content_hash',
        'from "data_shape.lsrk" import gd_utf8',
        'from "arguments.lsrk" import GcQueuedArgs, GcArgumentState, gc_args_new',
        part('types.lsrk', 'record GcContentEdit:', '\n\n'),
        part('content/authoring.lsrk', 'const GC_CONTENT_NONE:', '\n'),
        part('content/command_value.lsrk', 'fn gc_content_width(', 'fn gc_content_number('),
        part(r, 'record GcContentSearch:', 'pub fn gc_look_rows_set('),
        part(r, 'pub fn gc_content_codec(', '@export_abi'),
        part(c, 'const GC_CONTENT_LIMIT:', '// Canonical storage'),
        part(c, 'fn gc_content_seal_blob(', 'pub fn gc_content_blob_history('),
        part(c, 'record GcContentSession:', '// World construction'),
    ]).replace('@export_abi\n', '').replace('pub fn ', 'fn ')
    for name in ('GcContentSession', 'GcContentWork', 'GcContentValue'):
        text = text.replace('record ' + name + ':', 'pub record ' + name + ':')
    for name in ('gc_content_initialise', 'gc_content_check_source', 'gc_content_admit',
                 'gc_content_empty_work', 'gc_registration_supplied', 'gc_registration_computed',
                 'gc_content_make_blob', 'gc_content_add'):
        text = text.replace('fn ' + name + '(', 'pub fn ' + name + '(')
    return text


if __name__ == '__main__':
    Path('loadcontent_ops.lsrk').write_text(source(Path(sys.argv[1])))
