"""Exercise append failures without exhausting the machine's allocator.

Keep the original functions in the test module. Repeat their actual bodies
(including edits in kmutate copies), substituting only the append provider.
The ordinary replay exercises the real allocator on the same inputs.
"""
from pathlib import Path

def allocation_tests(body):
    a=body.index('fn web_bindings_frame_body(')
    b=body.index('// kind 0 When,',a)
    helpers=body[a:b]
    for original in ('each','frame_body','put','row_number'):
        helpers=helpers.replace('web_bindings_'+original+'(', 'web_bindings_limited_'+original+'(')
    return '\n'+helpers+Path('oracle/allocation.lsrk').read_text()
