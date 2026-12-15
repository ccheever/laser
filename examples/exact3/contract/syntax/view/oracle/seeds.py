"""One independent fault per production. Route by the unused final frame
word so every call sees exactly one mutation, even across nested rules."""
from pathlib import Path
import re,sys
# Anchor at the start of a condition. True forces that branch and False
# skips it. The status/row/cursor comparisons are the ordinary replay.
seeds=[
 ('anatomy','count==0',True),
 ('theme','f[5]!=1',True),
 ('color_profile','not dashed',True),
 ('decorations','not atom and',False),
 ('decorations','atom and cs_p_at_state',False),
 ('keyframes','not (offset>=',True),
 ('parts','not state_ok or',True),
 ('states','f[13]==CS_NONE or combined',True),
 ('imports','cs_p_at_ident(p:, tokens:, text:, word: b"as")',False),
 ('imports','cs_p_eat_punct(edit p:, tokens:, text:, word: b".")',False),
 ('imports','cs_p_at_ident(p:, tokens:, text:, word: b"uses")',False),
 ('members','field<3',False),
 ('members','f[0]==1 and cs_view_clause',False),
 ('members','f[7]!=0',False),
 ('members','previous!=CS_NONE',False),
 ('view','f[0]==0 and not cs_view_indent',True),
 ('view','f[0]==2 or not cs_p_block_more',True),
 ('view','not cs_p_eat_punct(edit p:, tokens:, text:, word: b"(")',True),
 ('view','cs_p_at_continuation',False),
 ('view','context.len!=2',True),
 ('view','not cs_p_at_punct(p:, tokens:, text:, word: b"=>")',True),
 ('regions','(f[0]==2 or f[0]==3) and f[5]==0',False),
 ('regions','cs_p_at_ident(p:, tokens:, text:, word: b"key")',False),
 ('regions','f[11]==CS_NONE',False),
 ('function','rule==1',False),
 ('assertions','cs_p_at_ident(p:, tokens:, text:, word: b"do")',False),
 ('assertions','cs_p_at_ident(p:, tokens:, text:, word: b"provide")',False),
 ('style','f[7]!=0 and f[14]==CS_NONE',False),
 ('style','part or cs_p_at_state',False),
 ('api','method and not cs_token_word',False),
]
def prepare():
    root=Path(__file__).parents[1]
    source=Path('joined.lsrk').read_text()
    assert 'f[31]' not in source
    changed_modules={}
    for op,(module,key,force) in enumerate(seeds,1):
        segment=changed_modules.setdefault(module,(root/(module+'.lsrk')).read_text())
        matches=[line for line in segment.splitlines() if 'if '+key in line]
        assert len(matches)==1,(op,matches)
        line=matches[0]
        assert source.count(segment)==1,(op,line)
        prefix,condition=line.split('if ',1)
        cond,tail=condition.rsplit(':',1) if condition.endswith(':') else condition.partition(': return ')[::2]
        if tail: tail='return '+tail
        assert not tail or tail.startswith('return '),(op,line)
        guard=f'f[31]=={op} or' if force else f'f[31]!={op} and'
        changed=prefix+'if '+guard+' ('+cond+'):'+(' '+tail if tail else '')
        changed_modules[module]=segment.replace('\n'+line+'\n','\n'+changed+'\n')
        source=source.replace(segment,changed_modules[module])
    Path('seeded.lsrk').write_text(source)
    helper=(root/'oracle/requests.lsrk').read_text()
    helper=helper.replace('  let r=cs_view_step(', '  f[31]=op\n  let r=cs_view_step(')
    helper=helper.replace('  if r.status!=','  f[31]=0\n  if r.status!=')
    Path('faults.lsrk').write_text(helper)
if __name__=='__main__':
    if len(sys.argv)==1:prepare()
    else:
        text=Path(sys.argv[1]).read_text()
        failed=set(map(int,re.findall(r'FAIL test_cs_view_op(\d+)_',text)))
        missing=set(range(1,1+len(seeds)))-failed
        assert not missing,sorted(missing)
        print(len(failed),'production mutations refused')
