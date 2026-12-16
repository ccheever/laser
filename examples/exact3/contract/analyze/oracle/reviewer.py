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

# Round 2 n07, n08, n10 and n12. Round 3 repeated the same edits.
faults.extend([
    ('share|wakelock|window','share|window'),
    ('exitPictureInPicture|openDevTools','exitPictureInPicture'),
    ('owner==0 or ca_tag(x:, i: ca_child(x:, i: owner))==CA_ARM','owner==0'),
    ('if ca_is(x:, a: src, s: b"exactTime"): w[12]=w[12]|8',
     'if ca_is(x:, a: src, s: b"exactTime"): w[12]=w[12]|0'),
])

# A lost field lookup must be visible in handler advice.
faults.append(('tag: CA_FIELD, key: node', 'tag: CA_FIELD, key: shape'))

# Round 4 M5. The framed diagnostic must quote NUL in a displayed name.
faults.append(('p=ca_byte(edit d:, p:, v: ca_encoded(ch: v))',
               'p=ca_byte(edit d:, p:, v: v)'))

# Round 4 scaling changes. Missing the final slot and treating a read
# beyond the owner as present must both change the public verdict.
faults.extend([
    ('if w[2*k+1]==0: return w[2*k]', 'if w[2*k+1]==0 and k+1<count: return w[2*k]'),
    ('if ca_tag(x:, i: own)!=CA_OWN: return false', 'if ca_tag(x:, i: own)!=CA_OWN: return true'),
    ('if ca_tag(x:, i: owner)!=CA_LETVIEW: break', 'if true: break'),
])

# Round 5 N18 and N21. Both change equality at an exclusive boundary.
faults.extend([
    ('point>=CA_ESCAPES.read_u32_le(mid*8+4)', 'point>CA_ESCAPES.read_u32_le(mid*8+4)'),
    ('if n==size:\n        let allowed=', 'if n>=size:\n        let allowed='),
])

# The first same-name declaration can be a source followed by a send.
faults.append(('m=ca_next(x:, i: m)\n  return false\n\nfn ca_walk_action',
               'm=0\n  return false\n\nfn ca_walk_action'))

# Keep all recursive witnesses and spell empty names as text in diagnostics.
faults.extend([
    ('if w[13]==0:', 'if true:'),
    ('if cycle or ca_tag(x:, i: key)==CA_THEN:',
     'if cycle and ca_tag(x:, i: key)==CA_THEN:'),
])
