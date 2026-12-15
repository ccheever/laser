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
changes += [
    ('plural','if n<=2: return as_u32(n)','if n<=2: return 0'),
    ('parse','s: b"few"): return 3','s: b"few"): return 4'),
    ('name','b: b"many"','b: b"Many"'),
    ('pseudo','literal*35','literal*55'),
    ('compile','if not wildcard:', 'if wildcard:'),
    ('duplicate','duplicate MF2 variant','repeated MF2 variant'),
    ('selector','msg.numeric_plural=input.len!=0','msg.numeric_plural=input.len==0'),
    ('references','if not names.push(msg.text_or_selector)', 'if not names.push(plan_texts_empty())'),
    ('evaluate','if plural!=PLAN_NONE: return plural','if plural!=PLAN_NONE: return fallback'),
    ('audit','kind: 4, locale:, key:', 'kind: 3, locale:, key:'),
    ('mismatch','kind: 3, locale:, key:','kind: 4, locale:, key:'),
]
