"""Stage the columns solver from canonical K sources without Rust or the oracle."""
from pathlib import Path
import sys

root = Path(__file__).resolve().parents[1]
portable = ['vendor/layout/api/shared', 'vendor/layout/unit/lib',
            'vendor/layout/api/core/budget', 'vendor/layout/api/core/types',
            'vendor/layout/api/graph/lifetime', 'vendor/layout/api/graph/values', 'vendor/layout/api/lengths/percentage',
            'vendor/base/libm/integral', 'vendor/layout/block/shared',
            'vendor/layout/block/geometry/geometry', 'vendor/layout/block/geometry/metrics',
            'tracks', 'types', 'shared/columns_factory', 'lib', 'intrinsic']
modules = ['vendor/base/fields', 'vendor/base/cursor'] + portable + ['tree', 'input', 'record', 'edges', 'scope', 'scan', 'pieces',
                      'cut', 'balance', 'positioned_flow', 'frame']


def joined(files):
    # Select whole declarations from the frozen producer sources. The
    # remainder uses unrelated style, table and sizing services.
    def source(name):
        text = (root/(name+'.lsrk')).read_text()
        if name == 'shared/columns_factory':
            return text.replace('pub fn ', '@export_abi\nfn ')
        if name == 'vendor/layout/block/shared':
            return text[text.index('pub record LbMetrics:'):].split('\n\n', 1)[0]
        if name == 'vendor/layout/block/geometry/geometry':
            return text[:text.index('fn lb_join(')]
        if name == 'vendor/layout/block/geometry/metrics':
            return (text[text.index('fn lb_flag('):text.index('fn lb_column_content(')] +
                    text[text.index('fn lb_clamp_size('):text.index('fn lb_metrics_inner(')])
        return text
    text = '\n'.join(source(x) for x in files)
    if 'vendor/base/fields' in files:
        text = text.replace('from "fields.lsrk" import BaseCursor', '')
    return text


def stage(dest, full=True):
    dest.mkdir(parents=True, exist_ok=True)
    for name in ('frames', 'solvers', 'factories', 'layout_walk', 'layout_job'):
        src = root/'vendor/layout/api/shared'/(name+'.lsrk')
        (dest/src.name).write_bytes(src.read_bytes())
    for name in ('columns_binding', 'columns_factory'):
        src = root/'shared'/(name+'.lsrk')
        (dest/src.name).write_bytes(src.read_bytes())
    if full:
        # Keep the canonical solver and its private helpers together. The
        # shared job types cross the module boundary by import.
        src = joined([m for m in modules if m != 'shared/columns_factory'])
        src = src.replace('@export_abi\n', '').replace('\nrecord Lc', '\npub record Lc')
        for name in ('LaNodeKey', 'LaLayoutRect', 'LaOptionalUnit', 'LaBaselines'):
            src = src.replace('\nrecord '+name+':', '\npub record '+name+':')
        src = src.replace('\nfn lc_load_', '\npub fn lc_load_')
        for name in ('style', 'project_box', 'column_item', 'tracks', 'intrinsic_request', 'intrinsic_step', 'retained', 'anchor', 'decode', 'encode'):
            src = src.replace('\nfn lc_'+name+'(', '\npub fn lc_'+name+'(')
        (dest/'columns.lsrk').write_text(joined(['shared/columns_frame'])+'\n'+src)


if __name__ == '__main__':
    stage(Path(sys.argv[1]))
