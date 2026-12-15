# One wrong decision per scratch source. Only a failed test counts.
changes=[
    ('hour','return 23','return 12'),
    ('escape','esc!=123','esc!=122'),
    ('placeholder','x.offset-text.offset','x.offset-text.offset+1'),
    ('fill','as_u64(x.len)>remaining','as_u64(x.len)>=remaining'),
    ('format_tag','b" h23"','b" h24"'),
    ('validate','formats!=rows.len','formats>rows.len'),
    ('resolution','tag.len=n-1','tag.len=0'),
    ('localized','if found!=PLAN_NONE: return found','if found!=PLAN_NONE: return PLAN_NONE'),
    ('cycle','if format.len==0','if format.len!=0'),
]
