"""One reproducible negative control for each family of decisions."""
from pathlib import Path
import re,subprocess

def negative(raw,tests,work,laser,run):
    mutations=[
        ('bypass', 'if meta.len<6: return SS_BAD\n\tmeta[4]=0',
         'if meta.len<6: return SS_BAD\n\tif meta.len==6: return 0\n\tmeta[4]=0'),
        ('slot','if current>=64:','if current>64:'),
        ('timer','remaining<250000000','remaining<249999999'),
        ('entropy','if entropy.len!=32 or dst.len<64:', 'if false:'),
        ('entropy_both','if entropy.len!=32 or dst.len<64:', 'if entropy.len!=32 and dst.len<64:'),
        ('options','if phase==0:\n\t\tfor i in 0..<8:', 'if phase==1:\n\t\tfor i in 0..<8:'),
        ('path','if at!=1: break','if false: break'),
        ('auth','and h.auth!=1:', 'and h.auth==1:'),
        ('wire','b"Conflict"','b"conflict"'),
        ('html','credentials:\'omit\'','credentials:\'same-origin\''),
        ('route','if post: return 3','if post: return 2'),
        ('operation','if not payload: return n','if not payload: return SS_BAD'),
        ('decode','if text[i+1]==43: a=0','if text[i+1]==43: a=1'),
        ('pointer','if pointer[i]==49: c=47','if pointer[i]==49: c=48'),
    ]
    cases={'entropy':'entropy_atomicity','entropy_both':'entropy_atomicity','options':'options','bypass':'request_0','slot':'admission','timer':'progress','path':'next_component_extent',
           'auth':'requests','wire':'heads','html':'html','route':'routes','operation':'operations',
           'decode':'decodes','pointer':'pointers'}
    names=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
    result={}
    for label,before,after in mutations:
        assert raw.count(before)==1,before
        prefix={'heads':'head_','requests':'request_','decodes':'decode_'}.get(cases[label],cases[label])
        targets=[x for x in names if x.startswith('test_'+prefix)]
        assert targets
        entry='\npub fn ss_negative() -> u32:\n\tfacets no_gc, fuel\n'
        entry+=''.join(f'\tif not {name}(): return {i}\n' for i,name in enumerate(targets,1))
        file=work/(label+'.lsrk')
        file.write_text(raw.replace(before,after)+'\n'+tests+entry+'\treturn 0\n')
        failure=int(run(laser,'run',file,'--entry','ss_negative').strip())
        assert 0<failure<=len(targets),label
        result[label]=targets[failure-1]
    return result
