"""Replay the complete projected values and error text from the Rust pin."""
import json

def surface_rows(kind,doc,answer,size,lit):
    keys=kind=='keys'
    s=f'var tmp: FixedArray[u8, {size}]=fixed_new()\n\t'
    s+=f'let rows=cli_surface_read(keys: {str(keys).lower()},state: 1,input: {lit(doc)},edit tape: tape.as_mut_slice(),edit doc: buf.as_mut_slice(),edit projected: tmp.as_mut_slice(),edit dst: dst.as_mut_slice())\n\t'
    if not keys and 'Err' in answer:
        msg=answer['Err']
        return s+f'if rows!=-2 or tape[0]!={len(msg.encode())} or not dst.as_slice().eq_at(0,{lit(msg)}): return false\n\t'
    table=json.loads(answer if keys else answer['Ok'])
    fields=[]
    for name,items in table.items():
        fields.append((1,name))
        if keys:
            for action,values in items.items():
                fields.append((2,action))
                fields.extend((3,v) for v in values)
        else:
            fields.extend((3,v) for v in items)
    if keys and not fields: return s+'if rows!=0 and rows!=-3: return false\n\t'
    s+=f'if rows!={3*len(fields)}: return false\n\t'
    offset=0
    for j,(tag,text) in enumerate(fields):
        length=len(text.encode())
        s+=f'if tape[{3*j}]!={tag} or tape[{3*j+1}]!={offset} or tape[{3*j+2}]!={length} or not dst.as_slice().eq_at({offset},{lit(text)}): return false\n\t'
        offset+=length
    return s

def shape(v,lit):
    src,literal,shaped,valid,used,want,name,target,detail,error=v
    s='var msg: FixedArray[u8, 256]=fixed_new()\n\t'
    def request(step,ok,value,expected):
        return f'if cli_surface_resource(step: {step},ok: {str(ok).lower()},source: {lit(src)},resource: {lit(name)},literal: {lit(target)},value: {lit(value)},edit dst: msg.as_mut_slice())!={expected}: return false\n\t'
    s+=request(0,False,'',1)
    for step,ok,value,next_op in [(1,literal,'',2),(2,shaped,'',3 if src=='exactCanvasPerformance' else 4),(3,valid,detail,4),(4,used,target,0)]:
        if step==3 and src!='exactCanvasPerformance': continue
        s+=request(step,ok,value,next_op if ok else len(error.encode())+4)
        if not ok:
            s+=f'if not msg.as_slice().eq_at(0,{lit(error)}): return false\n\t'
            break
    return s
