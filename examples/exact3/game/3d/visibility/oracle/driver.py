from pathlib import Path
import re,shutil
base=Path('visibility/oracle').resolve()

def harvest(run,work,src,flags,update):
    for name in ('culling.rs','shape_order.rs','panes.rs','text.rs','pane.wgsl'):
        shutil.copy(src/name,work)
    part=re.search(r'(?m)^const STAND_PART: u32 = .+?;', (src/'producer.rs').read_text())[0]
    (work/'part.rs').write_text(part+'\n')
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','observe.rs','-o','observe')
    run('./observe')
    for name in ['cells','placements','pipelines','plain','shadowed','pane']:
        data=(work/(name+('.wgsl' if name=='pane' else '.bin'))).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(path.read_text()),'visibility drift in '+name

def cases(info,literal):
    code=''
    info['vectors']={}
    for name,count,stride in [('cells',20,12),('placements',576,84),('pipelines',6,84),('plain',1,0),('shadowed',1,0),('pane',1,0)]:
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if stride: assert len(data)==count*stride
        code+=literal('G3_VIS_'+name.upper(),data)
        info['vectors'][name]=count
    return code+'\n'+(base/'visibility.lsrk').read_text()+'\n'

mutations=[]

mutations += [
 ('if registered: return G3Progress', 'if not registered: return G3Progress'),
 ('if metres==0 or metres>=0x7f800000','if metres==0 or metres>0x7f800000'),
 ('metres: f32_to_bits(16.0)','metres: f32_to_bits(8.0)'),
 ('if sockets: flag=1','if sockets: flag=0'),
 ('bound_first: first, bound_count: prior','bound_first: first, bound_count: 0'),
 ('if order.cell==0 or step>shapes','if order.cell==0 or step>=shapes'),
 ('target: order.cell, first: 0, count: shapes','target: order.cell, first: 0, count: 0'),
 ('order.bound_count>=0xffffffff-order.bound_first','order.bound_count>0xffffffff-order.bound_first'),
 ('op: 2, target: step-1','op: 2, target: step'),
 ('slot-order.bound_first!=order.bound_count','slot-order.bound_first==order.bound_count'),
 ('table[slot]=handle','table[slot]=handle+1'),
 ('next.bound_count=next.bound_count+1','next.bound_count=next.bound_count+2'),
 ('return order.cell!=0','return order.cell==0'),
 ('part==65532 and order.sockets!=0','part==65532 or order.sockets!=0'),
 ('shape>=order.bound_count or order.bound_first','shape>order.bound_count or order.bound_first'),
 ('or shape>=table.len-order.bound_first','or shape>=table.len-order.bound_first or shape+1==table.len-order.bound_first'),
 ('table[order.bound_first+shape]','table[shape]'),
 ('not old or prior_sort!=sort','old or prior_sort!=sort'),
 ('prior_sort!=sort or prior_words','prior_sort==sort or prior_words'),
 ('prior_words!=words or prior_payload','prior_words==words or prior_payload'),
 ('or prior_payload!=payload','or prior_payload==payload'),
 ('if bound: key=spatial','if not bound: key=spatial'),
 ('if bound: op=1','if bound: op=2'),
 ('first: 0, count: 2, bits: key','first: 0, count: 1, bits: key'),
 ('if not shadowed: return kept','if shadowed: return kept'),
 ('return kept+as_u64(suffix.len)','return kept+as_u64(suffix.len)+1'),
 ('lit_shadow(in, front)', 'lit_shadow(in, back)'),
 ('if sun==0: return g3_values_name','if sun==1: return g3_values_name'),
 ('if sun==1: return g3_values_name','if sun==2: return g3_values_name'),
 ('if step==0: return g3_visibility_request(op: 1, target: 0','if step==0: return g3_visibility_request(op: 2, target: 0'),
 ('step>4 or (step>2 and not shadowed)','step>3 or (step>2 and not shadowed)'),
 ('step>2 and not shadowed','step>2 and shadowed'),
 ('first>0xffffffff-(step-1)','first>=0xffffffff-(step-1)'),
 ('let sun=(step-1)/2','let sun=step/2'),
 ('target: 4+side','target: 3+side'),
 ('offset: 7+8*as_u64(sun)','offset: 7+4*as_u64(sun)'),
 ('count: 1-side','count: side'),
]
