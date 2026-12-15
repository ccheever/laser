"""Check the consumer with variant controllers and the actual plan loans."""
from pathlib import Path
import re
from vectors_context import data


def mutations(run,body,tests,oracle):
    _,cases=data(oracle)
    def select(case,key,host=b'ios',site=None):
        for i,(op,row) in enumerate(cases):
            if op!='query':continue
            name,k,h,ids,req,points,expected=row
            if (name,k,h)!=(case,key,host):continue
            if site is None and ids:continue
            if site is not None and (len(ids)!=12 or ids[0]!=site):continue
            if not expected:continue
            return i
        raise AssertionError((case,key,host,site))
    first=lambda op:next(i for i,row in enumerate(cases) if row[0]==op)
    binding=select('bindings',b'value.style.field_sizing')
    native=select('commands',b'command.copyText')
    preview=select('commands',b'command.copyText',b'preview')
    event=select('commands',b'handlers.event.PrEss')
    svg=select('svg',b'regions.container')
    locale=first('locale')
    next_key=first('next')
    seeds=[
        ('binding type','binding: 2-p[b]','binding: 1-p[b]',binding),
        ('style choice','sid=xcli_admit_lookup(name:,style: true)','sid=xcli_admit_lookup(name:,style: false)',binding),
        ('wire identity','arg: p[b+1]','arg: p[b+1]+1',binding),
        ('native entry','work[action]==0','work[action]!=0',native),
        ('named action','same: cp_bytecode_word(p:,text:,id:,word: name)','same: false',preview),
        ('command PC','arg: at)','arg: at+1)',preview),
        ('handler event','op: 7,index: as_u64(i)','op: 4,index: as_u64(i)',event),
        ('handler spelling','sc_ci(a: name,b: names.tail','sc_eq(a: name,b: names.tail',event),
        ('arm required','p[row]==~0','p[row]!=~0',svg),
        ('root drawing','name: b"svg"','name: b"text"',svg),
        ('node spelling','sc_ci(a: name,b: SC_ROM','sc_eq(a: b"miss",b: SC_ROM',select('svg',b'node.SVG')),
        ('authored binding','tag: 4,id:','tag: 3,id:',select('bindings',b'table.texts',site=4)),
        ('explicit handler','op: 7,index: as_u64(a)','op: 4,index: as_u64(a)',select('commands',b'table.texts',site=1)),
        ('resource source','op: 8,index: as_u64(a)','op: 4,index: as_u64(a)',select('modules',b'table.texts',site=6)),
        ('catalog name','b"strings/"','b"string/"',locale),
        ('catalog extension','b".json"','b".jsn"',locale),
        ('discard invalid span','if at==~0: continue','if at!=~0: continue',svg),
        ('source identity','x: points[j])','x: points[j]+1)',binding),
        ('cursor','as_u64(end+8)','as_u64(end+7)',next_key),
        ('explicit empty set','reply[2]=i','reply[2]=i+1',next_key),
        ('increment once','reply[3]=errors+1','reply[3]=errors+2',next_key),
    ]
    controller=Path('admission/context.lsrk').read_text()
    controller=controller[controller.index('// Requests'):].rstrip()
    assert body.count(controller)==1
    parts=re.split(r'(?=pub fn test_xcli_context_)',tests)
    helpers,constants=parts[0].split('const XC_',1)
    shared=body+'\nconst XC_'+constants
    names=re.findall(r'\bfn (\w+)\(',controller+'\n'+helpers)
    pattern=re.compile(r'\b('+'|'.join(map(re.escape,names))+r')(?=\()')
    denied=[]
    for start in range(0,len(seeds),7):
        variants=[]
        for i,(label,before,after,case) in enumerate(seeds[start:start+7],start):
            assert controller.count(before)==1,(label,before)
            variant=controller.replace(before,after).replace('@export_abi\n','')
            test=next(t for t in parts if t.startswith('pub fn test_xcli_context_'+str(case)+'('))
            src=pattern.sub(lambda m:m[1]+'_fault'+str(i),variant+'\n'+helpers+test)
            variants.append(src.replace('pub fn test_xcli_context_',f'pub fn test_xcli_fault{i}_'))
            denied.append(label)
        result=run.replay(shared,'\n'.join(variants),True)
        assert result['failed']==len(variants) and result['passed']==0,(result,denied[start:])
        print('Rejected context faults',denied[start:],flush=True)
    return denied
