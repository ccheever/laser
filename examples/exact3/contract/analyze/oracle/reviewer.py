"""Exact edits from the audit. The list-tag boundary is exercised separately
by test_list_not_literal_set because it can consume scratch without changing
the public result."""
faults=[
    ("the media's `duration`", "the media's `length`"),
    ("hover|fullscreenchange|select", "hover|select"),
    ('nexttrack|stop"): return 20', 'nexttrack"): return 20'),
    ('b"PageUp"', 'b"PageUP"'),
    ('n: start-point)', 'n: start-point+1)'),
    ('if t==CA_LOCAL: child=', 'if false: child='),
    ('depth>=128 or steps==0', 'depth>=129 or steps==0'),
    ('steps: u32=4096','steps: u32=4097'),
    ('for k in given..<n:', 'for k in given+1..<n:'),
    ('index: 2-j)', 'index: 1+j)'),
    ('n: ca_line(x:, i: frame)', 'n: ca_col(x:, i: frame)'),
]
