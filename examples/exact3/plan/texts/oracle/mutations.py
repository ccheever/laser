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
    ('name','return (13<<32)+17','return (13<<32)+16'),
    ('pseudo','literal*35','literal*55'),
    ('compile','if not wildcard:', 'if wildcard:'),
    ('duplicate','duplicate MF2 variant','repeated MF2 variant'),
    ('selector','msg.numeric_plural=input.len!=0','msg.numeric_plural=input.len==0'),
    ('references','if not names.push(msg.text_or_selector)', 'if not names.push(plan_texts_empty())'),
    ('evaluate','if plural!=PLAN_NONE: return plural','if plural!=PLAN_NONE: return fallback'),
    ('audit','kind: 4, locale:, key:', 'kind: 3, locale:, key:'),
    ('mismatch','kind: 3, locale:, key:','kind: 4, locale:, key:'),
]
changes += [
    ('record_length','size=prefix.len+suffix.len+1','size=prefix.len+suffix.len+2'),
    ('marker','b"surface-arguments-v1','b"surface-arguments-v2'),
    ('record_field','x: fields.at(as_u32(slot-4)))','x: surface)'),
    ('truncation','record has no end','record ended'),
    ('control','c<=159','c<=127'),
    ('space','argument and plan_texts_space(c)','not argument and plan_texts_space(c)'),
    ('duplicate_record','arguments twice, differently','arguments twice'),
    ('bind_order','x.start+j), y: fields.at(y.start+j)','x.start+j), y: fields.at(x.start+j)'),
    ('bind_arity','if n>known.len:', 'if n>=known.len:'),
    ('bind_name','if not plan_texts_has_arg','if plan_texts_has_arg'),
    ('deduplicate','y: issue.argument)==0: return true','y: issue.argument)==0: return false'),
    ('surface_name','return issue.surface','return issue.argument'),
]
changes += [
    ('locale_owner', 'locale.kind!=2 or locale.owned', 'locale.kind!=2 or false'),
    ('format_slot','format.owned or format.late','format.owned or false'),
    ('format_persist','format.persist or format.id','false or format.id'),
    ('slot_kind','locale.kind!=2','locale.kind==2'),
    ('prefix_budget','if n<=result.len:', 'if n<result.len and n!=5:'),
    ('constant','return PLAN_MAX_STRING','return PLAN_MAX_STRING-1'),
]
changes += [('diagnostic_budget','error.len>limit','error.len>=limit')]
changes += [
    ('wrong_size','if at!=limit and limit!=PLAN_TEXTS_UNSIZED:', 'if at==limit and limit!=PLAN_TEXTS_UNSIZED:'),
    ('advance', 'or n>limit-at:', 'or n>=limit-at:'),
    ('borrow', 'if named: surface=', 'if not named: surface='),
    ('wrong_tag','data.len!=1 or data[0]>1','data.len!=1 or data[0]>2'),
    ('field_end','pc==count*2+3: return 3','pc==count*2+3: return 0'),
]
changes += [('count_guard', 'count>0x7ffffffffffffffd','count>=0x7ffffffffffffffd')]
changes += [
    ('lookup_equal','y: key)<=0: base=mid','y: key)<0: base=mid'),
    ('lookup_early','if plan_texts_cmp(data:, x: row.key, y: key)<=0: base=mid',
     'if plan_texts_cmp(data:, x: row.key, y: key)==0: return mid\n\t\tif plan_texts_cmp(data:, x: row.key, y: key)<0: base=mid'),
]
changes += [
    ('cursor_value','if used>remaining:', 'if used>=remaining:'),
    ('cursor_literal','if as_u64(raw.len)>remaining:', 'if as_u64(raw.len)>=remaining:'),
    ('cursor_fallback','used=state[2]', 'used=0'),
    ('cursor_offset','state[0]=as_u64(at)', 'state[0]=as_u64(data.len)'),
    ('cursor_selection','select_only: op==26', 'select_only: false'),
]
