from pathlib import Path
lines=Path('guards.txt').read_text().splitlines()
assert len(lines)==9
print('pub fn test_gc_queue_guard() -> bool:')
print(' let first=gc_sim_record_inputs(active: false, spent: 0)')
print(' if first.generation!=1 or first.action!=2 or first.capsule: return false')
print(' var spent=first.generation')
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
  let same=gc_input_recording_attach(detached:, active: true, generation: 1, capsule: false)
  if same.action!=0 or gc_input_recording_is_attached(detached)!={back}: return false''')
print(f''' if not gc_queue_may_restore(active: true, current: 1, saved: 1): return false
 if gc_input_recording_drop(true)!=0: return false
 return (not gc_queue_may_restore(active: true, current: spent+1, saved: 1))=={lines[-1]}''')
