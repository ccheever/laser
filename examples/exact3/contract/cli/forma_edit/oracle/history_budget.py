"""Add a test-only instance of the current helper with a one-byte right arena.

The full original module and its tests run alongside the instance. Read
the helper from the current kmutate trial so both have the same logic.
"""
from pathlib import Path

def limited(source):
    start=source.index('fn cli_fe_order_edit(')
    body=source[start:source.index('\nfn cli_fe_valid_history(',start)]
    allocation='var right: Arena[u32]=arena_new(0)'
    assert body.count(allocation)==1
    return body.replace('fn cli_fe_order_edit(', 'fn cli_fe_order_limited(').replace(
        allocation,'var right: Arena[u32]=arena_new(1)')

if __name__=='__main__':
    print(limited(Path('compare.lsrk').read_text()))
