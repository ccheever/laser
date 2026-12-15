"""Independent single-site variants in one laser test compilation."""
from pathlib import Path
import json,re

# The witness is the unchanged passing test with only its callee renamed.
# A helper fault also needs its immediate consumer under the same suffix.
FAULTS=[
    ('missing_operand','state','router!=4294967295 and router==arg','router==arg'),
    ('record_order','records','if result!=0:', 'if result==1:'),
    ('keyed_admission','keyed','router or pages','router and pages'),
    ('count_limit','count','value>4294967295','value>=4294967295'),
    ('state_refusals','state','if owner and persist:', 'if owner or persist:'),
    ('diagnostics','cycle','derives.cycle','derives.order'),
    ('bad_reference','omit_unread_viewport','if refs[i]>=platform.len: return -3','if refs[i]>=platform.len: return -1'),
    ('mark_after_child','decode','marks[0]=1','marks[0]=0'),
    ('gate_range','gates','index>4294967295-start','index>=4294967295-start'),
    ('admission_precedence','resource','if placeholder:', 'if false:'),
    ('mount_seam','request_mount','resources[i]>7','resources[i]>=7'),
    ('fetch_order','fetch','if paginated:','if false:'),
    ('argument_access','access_needed','not pages and not routes','not pages or not routes'),
    ('order_failures','reorder order_gates','if hook.len==45:', 'if false:'),
    ('section_zero','section','if a<0: return err','if a<=0: return err'),
    ('dynamic_bytes','at','if s[offset+j]!=word[j]','if false'),
    ('page_flow','page_step','if app: return 9','if app: return 6'),
    ('wire_actions','wire_step','done==5 and development','done==5 or development'),
    ('member_actions','member_step','if app: return 6','if app: return 5'),

    ('gate_only','can_reask','if gates[i]!=0: return true','if false: return true'),
    ('carrier_3','carrier','if tag==3: return 1','if tag==2: return 1'),
    ('invalid','carrier','tag>7','tag>8'),
    ('secret','carrier_error','dst.len<WEB_SOURCES_SECRET.len','dst.len<=WEB_SOURCES_SECRET.len'),
    ('reversed_hooks','section members','if b<0: return err-1','if b<=0: return err-1'),
    ('invalid_child','types','if fields[i]>=count: return false','if fields[i]>=count: return true'),
    ('check_order','projection_checks','duplicate=true','duplicate=false'),
    ('rewrite_all_or_none','reference','if op==59 or op==60: return 17','if op==59 or op==60: return 9'),
    ('keyed_log','log','if keyed==1: k=web_sources_put','if false: k=web_sources_put'),
    ('origin','keyed_row','if not app:\n\t\tn=web_sources_put','if false:\n\t\tn=web_sources_put'),
    ('invalid_message','error','if code==-78:', 'if true:'),
    ('empty_arguments','encode','if n<0: return n\n\t\tvar kind: u32=6','if n<=0: return n\n\t\tvar kind: u32=6'),
    ('quote_chunks','quote','last-=2','last-=1'),
]

def check(code,tests,run,laser,work):
    source=code+'\n'+tests
    def function(name):
        match=re.search(r'^(?:pub )?fn '+name+r'\(.*(?:\n\t.*|\n(?=\n\t))*',source,re.M)
        assert match,name
        return match[0]+'\n'
    variants=[code]
    for i,(test,names,old,new) in enumerate(FAULTS):
        names=['web_sources_'+s for s in names.split()]
        changed='\n'.join(function(n) for n in names)
        assert changed.count(old)==1,old
        body=changed.replace(old,new)+'\n'+function('test_web_sources_'+test)
        for name in names:
            assert body.count(name+'(')>=2,name
            body=re.sub(r'\b'+name+r'\(',name+'_fault_'+str(i)+'(',body)
        variants.append(body)
    path=work/'mutants.lsrk'
    path.write_text('\n'.join(variants))
    result=json.loads(run(laser,'test',path,'--json',reject=True))
    if result['ok'] or result['failed']!=len(FAULTS) or result['passed']!=0:
        raise AssertionError(str(result)[:3000])
    return [dict(test=test,original=old,replacement=new) for test,_,old,new in FAULTS]
