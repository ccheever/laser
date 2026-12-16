def binding_source(tree, work, root):
    nodes=(tree/'contract/lower/src/nodes.rs').read_text()
    block=nodes[nodes.index('let mut competing ='):nodes.index('let handler_refs:')]
    (work/'bind.rs').write_text((root/'oracle/bind.rs').read_text().replace('// REFERENCE',block))

def binding_tests(raw):
    import json,struct
    tests=[]
    for i,line in enumerate(raw.splitlines()):
        active,keys,index,conflicts=line.split('\t')
        def words(s):
            return 'b"'+''.join('\\x%02x'%b for n in json.loads(s) for b in struct.pack('<I',n))+'"'
        tests.append(f'  if not cl_elements_replay(keys: {words(keys)}, active: {active}, ids: {words(index)}, flags: {words(conflicts)}): return false')
    return '''
fn cl_elements_replay(keys: Slice[u8],active: bool,ids,flags: Slice[u8]) -> bool:
  facets fuel
  var input: FixedArray[u32,48]=fixed_new()
  var index: FixedArray[u32,48]=fixed_new()
  var conflicts: FixedArray[u32,48]=fixed_new()
  for i in 0..<(keys.len/4):
    input[i]=keys.read_u32_le(i*4)
    conflicts[i]=9
  let n=cl_elements_bindings(keys: input.as_slice().take(keys.len/4), authored: active, edit winners: index.as_mut_slice(), edit competing: conflicts.as_mut_slice())
  if n!=ids.len/4: return false
  for i in 0..<n:
    if index[i]!=ids.read_u32_le(i*4) or conflicts[i]!=flags.read_u32_le(i*4): return false
  return true

pub fn test_cl_elements_binding_failure() -> bool:
  facets fuel
  var slots: Arena[u32]=arena_new(0)
  if not cl_elements_slots(edit slots:,count: 2,budget: 4) or slots.len!=4: return false
  for i in 0..<4:
    if slots.at(i)!=CL_NONE: return false
  var small: Arena[u32]=arena_new(0)
  if cl_elements_slots(edit slots: small,count: 2,budget: 3): return false
  if small.len!=3: return false
  if cl_elements_mask(0)!=0 or cl_elements_mask(1)!=1 or cl_elements_mask(2)!=3: return false
  if cl_elements_mask(262143)!=262143 or cl_elements_mask(262144)!=262143: return false
  if cl_elements_mask(4294967295)!=262143: return false
  var keys: FixedArray[u32,1]=fixed_new()
  var ids: FixedArray[u32,1]=fixed_new()
  var flags: FixedArray[u32,1]=fixed_new()
  if cl_elements_bindings(keys: keys.as_slice(), authored: true, edit winners: ids.as_mut_slice().take_mut(0), edit competing: flags.as_mut_slice())!=4294967295: return false
  if cl_elements_bindings(keys: keys.as_slice(), authored: true, edit winners: ids.as_mut_slice(), edit competing: flags.as_mut_slice().take_mut(0))!=4294967295: return false
  keys[0]=131072
  return cl_elements_bindings(keys: keys.as_slice(), authored: true, edit winners: ids.as_mut_slice(), edit competing: flags.as_mut_slice())==4294967295

pub fn test_cl_elements_bindings() -> bool:
  facets fuel
'''+'\n'.join(tests)+'\n  return true\n'
