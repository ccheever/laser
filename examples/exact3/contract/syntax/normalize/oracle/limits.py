"""Generate exact and short backing-loan checks from a real oracle pair."""
from pathlib import Path
import struct
from replay import load,literal
lines=[Path(__file__).with_name('abort.lsrk').read_text()+"\n"]
def emit(s):lines.append(s)
def fixture(i,d,b):
    widths=[4,8,4,4,1]*2
    fields=['rows','cells','ranges','edges','buf','dst','payload','spans','items','bytes']
    end=48+sum(a*w for a,w in zip(d[:5],widths))
    emit(f'fn cs_norm_limit_{i}() -> bool:')
    emit(f'  let b={literal(b[48:end])}')
    off=0
    args=[]
    for j,(name,n,w) in enumerate(zip(fields,d,widths)):
        emit(f'  var {name}: FixedArray[u{w*8}, {max(1,n)}]=fixed_new()')
        if j<5:
            at=f'{off}+k*{w}'
            v={1:f'b[{at}]',4:f'b.read_u32_le({at})',8:f'as_u64(b.read_u32_le({at})) | (as_u64(b.read_u32_le({at}+4))<<32)'}[w]
            if n:emit(f'  for k in 0..<{n}: {name}[k]={v}')
            args.append(f'{name}: {name}.as_slice().take({n})')
            off+=n*w
        else:args.append(f'edit {name}: {name}.as_mut_slice().take_mut(caps[{j-5}])')
    args.insert(5,'edit a: work.as_mut_slice().take_mut(caps[6])')
    args.insert(9,'edit kinds: kinds.as_mut_slice().take_mut(caps[5])')
    emit(f'  var kinds: FixedArray[u8, {d[7]//2}]=fixed_new()')
    emit('  var work: FixedArray[u64, 8192]=fixed_new()')
    emit('  var sizes: FixedArray[u32, 8]=fixed_new()')
    emit('  var caps: FixedArray[u32, 8]=fixed_new()')
    emit('  var used: u32=8192')
    emit('  for trial in 0..<36:')
    for j,n in enumerate(d[5:]+[d[7]//2,'used',8]):
        emit(f'    caps[{j}]={n}')
    emit(f'    var root: u32={d[0]//4-1}')
    emit('    if trial==9: root=CS_NONE')
    emit('    if trial==10: caps[6]=0')
    emit('    if trial==11: caps[6]=1')
    emit('    if trial==12: caps[6]=2')
    emit('    if trial==13: root=0')
    emit('    if trial==14: root=root+1')
    emit('    if trial==15: root=CS_NONE-1')
    emit('    if trial==16 or trial==17: root=CS_NONE')
    emit('    if trial==16: caps[7]=7')
    emit('    if trial==17: caps[6]=1')
    emit('    if trial>=18 and trial<35: caps[6]=used*(trial-18)/17')
    emit('    if trial>=1 and trial<=8:')
    emit('      if caps[trial-1]==0: continue')
    emit('      caps[trial-1]=caps[trial-1]-1')
    emit('    for k in 0..<8: sizes[k]=CS_NONE')
    emit('    let code=cs_normalize_merged(root:, '+', '.join(args)+', edit lengths: sizes.as_mut_slice().take_mut(caps[7]))')
    emit('    if trial==0 or trial==35:')
    expected=0 if b[4:8]==bytes([255])*4 else 1
    emit(f'      if code!={expected} or sizes[5]!={struct.unpack_from("<I",b)[0]}: return false')
    emit('      if trial==0: used=sizes[7]')
    emit('      if used!=sizes[7]: return false')
    emit('    else:')
    emit('      if trial==9 or (trial>=13 and trial<=15):')
    emit('        if code!=3: return false')
    emit('      else if code!=2: return false')
    emit('      for k in 0..<8:')
    emit('        if sizes[k]!=CS_NONE: return false')
    emit('  return true')
ids=[]
for i,d,b in load():
    if i in (2,6):
        fixture(i,d,b)
        ids.append(i)
    if i>=6:break
emit('@export_abi')
emit('pub fn test_cs_norm_limits() -> bool:')
emit('  return cs_norm_abort() and '+' and '.join('cs_norm_limit_%d()'%i for i in ids))
Path("limits.lsrk").write_text('\n'.join(lines)+'\n')
