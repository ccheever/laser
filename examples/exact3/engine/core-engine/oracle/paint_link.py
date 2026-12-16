"""Use the production colour resolver and counter policy in sibling graphs."""
from pathlib import Path


def source():
    border = Path('paint/border.lsrk').read_text()
    stack = Path('paint/stacking.lsrk').read_text()
    return (border[border.index('fn ce_colour('):border.index('// Pair result')] +
            stack[stack.index('@export_abi\nfn ce_stack_charge('):stack.index('@export_abi\nfn ce_declaration(')])


def sibling():
    return source().replace('@export_abi\nfn ', '@export_abi\npub fn ')


def cursor():
    code = Path('paint/sides.lsrk').read_text()
    start = code.index('fn ce_build_next(')
    return code[start:code.index('\n\n', start)] + '\n'
