"""Disable each adapter path in scratch and verify the oracle notices."""
def skip(oracle,work):
    source=(oracle/'adapter/parse.rs').read_text()
    disabled={'new':'CommandLine {argv:vec![String::new();args.len()+1],text:String::new(), packet:vec![]}',
              'span':'Range{file:String::new(),start:0,end:0,line:0,column:0}',
              'edit':'vec![]','target_at':'0','nearest':'None',
              'refusal':'Diagnostic::new(id,message)',
              'help_fix':'Fix::command("",Applicability::None,Vec::<String>::new())',
              'unknown_verb':'Diagnostic::new(ids::CLI_UNKNOWN_VERB,"")',
              'parse':'Err(vec![])'}
    for name,expr in disabled.items():
        position=source.index('fn '+name+('<' if name=='nearest' else '('))
        start=source.index('{',position)
        spaces=source[source.rfind('\n',0,position)+1:position]
        end=source.index('\n'+spaces[:len(spaces)-len(spaces.lstrip())]+'}',start)
        source=source[:start+1]+' '+expr+source[end:]
    (work/'skipped.rs').write_text(source)


def mutations(run, body, tests):
    import re
    # Retain all helpers and constants but run only the relevant vector for
    # each changed program. An invalid build does not count as a refusal.
    seeds = [
        ('starts', 'line_0', 'let head=8+4*n', 'let head=9+4*n'),
        ('span', 'line_6', 'dst[3]=as_u32(r.column)', 'dst[3]=as_u32(r.column)+1'),
        ('omission', 'line_0', 'if omit[j]==i: skip=true', 'if omit[j]!=i: skip=true'),
        ('replacement', 'line_1', 'if i==replace:', 'if i!=replace:'),
        ('last target', 'target_0', 'word: target): found=i', 'word: target): return i'),
        ('missing target', 'target_2', 'var found=n-1', 'var found=n'),
        ('platform refusal', 'unavailable_1', 'needs a Unix app session.', 'needs a session.'),
        ('diagnostic', 'refusal', 'text: b"Nothing ran."', 'text: b"Ran."'),
        ('help', 'fix_0', 'b"List the verbs"', 'b"List verbs"'),
        ('distance', 'nearest_2', 'if n<6: return 1', 'if n<6: return 0'),
        ('unknown', 'parse_42', 'b"` is not a verb"', 'b"` is no verb"'),
        ('absent verb', 'parse_32', 'b"no verb was given"', 'b"missing verb"'),
        ('option', 'parse_45', 'and not xcli_p_declared(', 'and xcli_p_declared('),
        ('inline', 'parse_49', 'if end<b: value=end+1', 'if end<b: value=end'),
        ('file', 'parse_21', 'if history[consumed]==0:', 'if history[consumed]!=0:'),
        ('malformed', 'parse_22', 'b"a file that exists"', 'b"an existing file"'),
        ('lower', 'parse_67', 'as_i64(bits[0])>=lo', 'as_i64(bits[0])>lo'),
        ('upper', 'parse_68', 'as_i64(bits[0])<=hi', 'as_i64(bits[0])<hi'),
        ('duplicate', 'parse_70', 'b"` is given twice"', 'b"` repeated"'),
        ('engine', 'parse_16', "Run it on the session's engine", 'Use the session'),
        ('extra', 'parse_8', 'b"Run it without the extra words"', 'b"Drop words"'),
        ('suggestion', 'parse_44', 'b"Did you mean `"', 'b"Maybe `"'),
        ('version', 'parse_6', 'if verb==0 and not asked:', 'if verb==0 and asked:'),
        ('redirect', 'parse_5', 'if asked and verb!=0:', 'if asked and verb==0:'),
        ('edited text','edited_0','begin=as_u64(xcli_p_start(line:, i: first)-base)','begin=0'),
        ('edited words','edited_0','if i!=0: p=xcli_copy(edit dst:, at: p, text: b" ")','if i==0: p=xcli_copy(edit dst:, at: p, text: b" ")'),
        ('position', 'parse_24', 'if g.read_u32_le(ref+8)!=0 and start<words:', 'if g.read_u32_le(ref+8)==0 and start<words:'),
    ]
    parts = re.split(r'(?=^pub fn test_|^fn |^const )', tests, flags=re.M)
    results=[]
    for label,key,before,after in seeds:
        assert body.count(before)==1, (label,before)
        want='pub fn test_xcli_'+key+'('
        case=''.join(p for p in parts if not p.startswith('pub fn test_') or p.startswith(want))
        assert case.count(want)==1
        out=run.replay(body.replace(before,after),case,True)
        assert out['failed']==1 and out['passed']==0, (key,out)
        results.append(dict(fault=label,case=key))
        print('Refused',label,flush=True)
    return results
