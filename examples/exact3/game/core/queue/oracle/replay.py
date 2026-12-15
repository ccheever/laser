from pathlib import Path
lines=Path('guards.txt').read_text().splitlines()
assert len(lines)==9
print('pub fn test_gc_queue_guard() -> bool:')
print(' let first=gc_sim_record_inputs(active: false, spent: 0)')
print(' if first.generation!=1 or first.action!=2 or first.capsule: return false')
print(' var spent=first.generation')
print(' var saved: FixedArray[u8, 41]=fixed_new()')
print(r' let jump=b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x04\x00\x00\x00jump"')
print(' let row=gc_queue_trace(edit log: saved.as_mut_slice(), used: 0, active: true, serial: 0, now: 0, event: jump)')
print(' if row.status!=0 or row.used!=41: return false')
print(' var detached=false')
for i,line in enumerate(lines[:-1]):
    live,parked,busy,back,count=line.split()
    print(f''' if true:
  if gc_input_recording_is_attached(detached)!={live}: return false
  let park=gc_input_recording_detach(detached:, generation: first.generation, capsule: false)
  if park.action!=1 or park.generation!=1 or park.capsule: return false
  detached=park.action==1
  let twice=gc_input_recording_detach(detached:, generation: 1, capsule: false)
  if twice.action!=0: return false
  let other=gc_sim_record_inputs(active: false, spent:)
  if other.generation!={i+2}: return false
  spent=other.generation
  let conflict=gc_input_recording_attach(detached:, active: true, generation: park.generation, capsule: park.capsule)
  if (conflict.action==4)!={busy} or gc_input_recording_is_attached(detached)!={parked}: return false
  if gc_input_recording_drop(false)!=3: return false
  let resume=gc_input_recording_attach(detached:, active: false, generation: park.generation, capsule: park.capsule)
  if resume.action!=2 or resume.generation!=1 or resume.capsule: return false
  detached=resume.action!=2
  let live_log=gc_sim_inputs_queued(log: saved.as_slice(), since: 0)
  if live_log.count!={count} or live_log.status!=0: return false
  let same=gc_input_recording_attach(detached:, active: true, generation: 1, capsule: false)
  if same.action!=0 or gc_input_recording_is_attached(detached)!={back}: return false''')
print(f''' if not gc_queue_may_restore(active: true, current: 1, saved: 1): return false
 if gc_input_recording_drop(true)!=0: return false
 return (not gc_queue_may_restore(active: true, current: spent+1, saved: 1))=={lines[-1]}''')

def literal(hexbytes):
    return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(hexbytes))+'"'

for i,line in enumerate(Path('admissions.txt').read_text().splitlines()):
    print(f'pub fn test_gc_queue_admission_{i}() -> bool:\n return gc_queue_test_admission({literal(line)})')

def begin(i,serial):
    print(f'''pub fn test_gc_queue_trace_{i}() -> bool:
 var log: FixedArray[u8, 320]=fixed_new()
 var used: u32=0
 var serial: u64={serial}''')

serial=0
begin(0,0)
for i,line in enumerate(Path('traces.txt').read_text().splitlines()):
    kind,*parts=line.split(' ')
    if kind=='view':
        since,cursor,n,size,ok,last=parts
        count,rows=last.split('|')
        print(f' if not gc_queue_test_view(log: log.as_slice().take(used), since: {since}, cursor: {cursor}, n: {n}, size: {size}, ok: {ok}, count: {count}, want: {literal(rows)}): return false')
    if kind=='event':
        now,cursor,status,data=parts
        print(f''' if true:
  let event={literal(data)}
  let req=gc_sim_input(event:, now: {now}, active: true, capsule: false, delivery: false, buffered: b"\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00", fault: 0)
  let code=gc_queue_finish(request: req, decoded: event.len==21, accept_any: false, content_code: gc_queue_content(false))
  if code!={status}: return false''')
        if status=='0':
            serial=int(cursor)
            print(f'''  let w=gc_queue_trace(edit log: log.as_mut_slice(), used:, active: true, serial:, now: {now}, event:)
  if w.status!=0 or w.serial!={cursor}: return false
  serial=w.serial
  used=w.used''')
    if kind=='release':
        through,confirmed,refused=parts
        print(f''' if true:
  let plan=gc_sim_release_inputs(log: log.as_slice().take(used), through: {through}, confirmed: {confirmed}, skip: false)''')
        if refused=='true':
            print('  if plan.status!=8 or plan.length!=used or plan.at!=0: return false')
        else:
            print('  if plan.status!=0 or plan.length!=0 or plan.at!=used: return false')
            print(' return true')
            begin(i+1,serial)
print(' return true')

for i in range(4):
    row=Path('normalized.txt').read_text().strip()[i*128:i*128+128]
    assert len(row)==128
    print(f'pub fn test_gc_queue_normalized_{i}() -> bool:\n return gc_queue_test_normalized({literal(row)})')

# Compare anchors using real Contact samples from the two-contact game.
contacts={}
for line in Path('admissions.txt').read_text().splitlines():
    d=bytes.fromhex(line)
    event=d[29:29+int.from_bytes(d[25:29],'little')]
    if event[9]==7 and event[0]==1:
        contacts[event[13],event[37]]=literal(event.hex())
print(f'''pub fn test_gc_queue_anchors() -> bool:
 let a={contacts[0,1]}
 let b={contacts[1,1]}
 let release={contacts[1,2]}
 if not gc_queue_consume(event: release, held: b, fault: 0): return false
 if gc_queue_consume(event: release, held: a, fault: 0): return false
 if gc_queue_consume(event: release, held: b, fault: 14): return false
 if gc_queue_consume(event: release, held: b"", fault: 0): return false
 if gc_queue_consume(event: b"", held: b, fault: 0): return false
 if gc_queue_consume(event: a.take(13), held: b, fault: 0): return false
 return not gc_queue_consume(event: release, held: b.take(13), fault: 0)''')

# A reserved topic is followed by a contact. Both rows must validate
# before the capsule refusal is published, even in this order.
message=literal('662a675d7e0a770011050000000a00000065786163742e6465762f0300000011662a')
print(f'''pub fn test_gc_queue_reserved_contact() -> bool:
 var pending: FixedArray[u8, 80]=fixed_new()
 pending[0]=2
 let end=gd_copy(edit dst: pending.as_mut_slice(), at: 4, src: {message})
 let total=gd_copy(edit dst: pending.as_mut_slice(), at: end, src: {contacts[1,2]})
 if total!=80: return false
 return gc_sim_check_capsule_inputs(pending.as_slice())==761''')
