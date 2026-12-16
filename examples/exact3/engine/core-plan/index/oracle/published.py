"""Join host entry points after the existing portable index fragments."""
from pathlib import Path
import platform
from schema import imported_owner
from budget import budgeted
from sources import body as portable, inline


def tree_template(narrow):
    source = portable(narrow)
    first = source.index('// The original tree stays valid')
    end = source.index('fn cp_index_place', first)
    return source[:first] + '// FRAGMENT\n' + source[end:]


def body(narrow=False):
    source = tree_template(narrow).replace('// FRAGMENT', inline('index/host/sum_tree.lsrk'))
    arm = str(platform.machine().lower() in ('arm64','aarch64')).lower()
    start = source.index('fn cp_index_lo(')
    end = source.index('fn cp_index_total(', start)
    rule = inline('index/host/ties.lsrk')
    for fn, high in [('lo','false'), ('hi','true')]:
        rule += f"""fn cp_index_{fn}(a, b: f64) -> f64:
	facets no_gc
	return cp_index_select(a:, b:, high: {high}, arm: {arm})

"""
    source = source[:start] + rule + source[end:]
    source = source.replace('if available>=floor: return available\n\treturn floor',
                            'return cp_index_hi(a: available, b: floor)')
    start = source.index('\tif op==52:')
    end = source.index('\tif op>=43 and op<=46:', start)
    call = '\tif op==52: return cp_index_receive(edit s:, edit msg:)\n'
    source = source[:start] + call + source[end:]
    start = source.index('fn cp_index_host(')
    return budgeted(source[:start] + inline('index/host/work.lsrk') + source[start:]
            + inline('index/host/geometry.lsrk') + inline('index/host/leases.lsrk')
            + inline('index/host/debug.lsrk'))


def owner():
    entry = Path('index/owner.lsrk').read_text()
    names = ('ids','prior','pins','spare','changes')
    fields = ''.join(f'\t{name}: Arena[{"u64" if name=="changes" else "u32"}]=arena_new(0)\n'
                     for name in names)
    entry = entry.replace('\tfn send(', fields+'\n\tfn send(')
    entry = entry.replace('return cp_index_host(', 'return cp_lease_send(')
    loans = ''.join(f'edit {name}:, ' for name in names)
    entry = entry.replace('edit view:, op:', 'edit view:, '+loans+'op:')
    entry += """
	fn leases(edit dst: Slice[u32]) -> bool:
		facets no_gc, fuel
		return cp_lease_read(ids:, edit dst:)

	fn bindings(edit dst: Slice[u64]) -> bool:
		facets no_gc, fuel
		return cp_lease_changes(changes:, edit dst:)
"""
    return imported_owner(body()) + entry
