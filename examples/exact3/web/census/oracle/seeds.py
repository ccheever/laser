"""Keep each explicit fault observable as a failed comparison after a successful build."""
from mutate import closure


def faults(program, tail, work, run, laser):
    pairs = [
        ('count<=1','count<1'),
        ('dst.len<why.len','dst.len<=why.len'),
        ('row.classes==2','row.classes==3'),
        ('count==recorded','count!=recorded'),
        ('not live or mixed','not live and mixed'),
        ('key.len>=8','key.len>8'),
        ('if not present: return 0','if present: return 0'),
        ('if not standalone and root_font','if standalone and root_font'),
        ('not inert and not dataset','not inert or not dataset'),
        ('and repeated and not dead','and repeated and dead'),
        ('if edges[at+8]==1','if edges[at+8]==0'),
        ('if command: return 2','if command: return 3'),
        ('if first_only and index!=0','if first_only and index==0'),
        ('counts[0]+=bytes','counts[0]+=1'),
        ('web.ts-check-skipped','web.ts-skipped'),
        ('if replace: order[kept-1]=row.ordinal','if not replace: order[kept-1]=row.ordinal'),
        ('if name.len==0: return web_census_put','if name.len!=0: return web_census_put'),
        ('if relative<0: return -1','if relative<0: return -2'),
        ('if not failure and detail.len==0','if failure and detail.len==0'),
        ('pos<0: return pos\n\tlet at','pos<0: return 0\n\tlet at'),
    ]
    if 'web_census_data(word:' in tail:
        pairs += [
            ('c>=97 and c<=122','c>97 and c<=122'),
            ('|head-status|','|head-statuZ|'),
            ('if current>=line','if current>line'),
            ('if message.eq_at(end-5','if not message.eq_at(end-5'),
            ('sign-in is not yet supported','sign-in was not supported'),
            ('return 0x200000000+','return 0x100000000+'),
        ]
    if 'web_census_entries(data:' in tail:
        pairs += [
            ('accept=destination==1 or','accept=destination==2 or'),
            ('while rows.len>0:', 'while rows.len>1:'),
            ('if m!=0: return -3\n\t\t\taccept=', 'if m==0: return -3\n\t\t\taccept='),
        ]
    pairs += [
        ('if next>=0: size=', 'if false: size='),
        ('if found<0 and as_u64', 'if found<=1 and as_u64'),
        ('if hatch==end and kind>0', 'if hatch!=end and kind>0'),
        ('if present and hatch<end', 'if not present and hatch<end'),
    ]
    pairs += [
        ('if baked: mask=1','if not baked: mask=1'),
        ('dead_length: dead[i]==1','dead_length: dead[i]==0'),
    ]
    pairs += [
        ('if row.document==current', 'if row.document!=current'),
        ('(mask&allowed)!=mask', '(mask&allowed)==mask'),
        ('if mask==3: tag=1', 'if mask==3: tag=5'),
    ]
    src = work/'seeded.lsrk'
    wasm = work/'seeded.wasm'
    count = str(tail.count('pub fn test_web_'))
    refused = []
    for good,bad in [('', '')]+pairs:
        if good:
            assert program.count(good)==1, good
        src.write_text(closure(program.replace(good,bad))+'\n'+tail)
        run(laser,'build',src,'--dev','--lean','--target=wasm32','-o',wasm)
        result = run('node','oracle/wasm.mjs',wasm,count,reject=bool(good))
        if good:
            assert 'test_web_' in result and 'AssertionError' in result, (good,result)
            refused.append(good)
    return refused
