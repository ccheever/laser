import ast,json,re

def input_source(root,crate):
    file=(crate/'src/nodes.rs').read_text().splitlines()
    body='\n'.join(file[905:1084])
    probe=(root/'oracle/private.rs').read_text().replace('// GESTURE',body)
    fixture=(crate/'src/dataset.rs').read_text()
    specs=re.findall(r'gesture="([^"]+)"',fixture)
    specs+=['tap(taps=2)','tap()','pan()','swipe(left, knee=64)','long-press()','height-drag()','x']
    probe=probe.replace('// FIXTURES',','.join(json.dumps(s) for s in dict.fromkeys(specs)))
    projection=(root/'oracle/adapter/projection.rs').read_text()
    return probe+'\n'+projection[projection.index('fn gesture_row'):]

def literals(tree):
    lines=(tree/'contract/lower/src/nodes.rs').read_text().splitlines()
    def string(n):
        return ast.literal_eval(re.search(r'"(?:[^"\\]|\\.)*"',lines[n-1])[0])
    codes=[286,296,310,434,470,520,532,636,656,658,674,867,None,887,1148,1188,1198,1200]
    messages={i:string(n).format('field',tag='box',name='field') for i,n in enumerate(codes,1) if n}
    for i,present in enumerate(['transformgeometry','transformrelease']):
        messages[20+i]=string(934).format(present=present,missing=['transformrelease','transformgeometry'][i])
    for i in range(8):
        messages[22+i]=string(1007).format(attr=string(1017+i*7),expect=string(1018+i*7))
    messages[30]=string(1078)
    return messages

def literal(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in s.encode())+'"'

def replay(lines,messages):
    cases=[]
    for line in lines.splitlines():
        spec,parsed,clauses,ids,errors=json.loads(line)
        codes=[next(i for i,s in messages.items() if s==err) for err in errors]
        assert codes==sorted(set(codes))
        mask=sum(1<<(i-20) for i in codes)
        def pack(ns):
            return 'b"'+''.join('\\x%02x'%n for n in ns)+'"'
        cases.append(f'  if not cl_elements_pairing(events: {pack(ids)},clauses: {pack(clauses)},parsed: {str(parsed).lower()},expected: {mask}): return false')
    tests='''
fn cl_elements_pairing(events,clauses: Slice[u8],parsed: bool,expected: u32) -> bool:
  facets fuel
  var e: FixedArray[u32,10]=fixed_new()
  var c: FixedArray[u32,48]=fixed_new()
  for i in 0..<events.len: e[i]=as_u32(events[i])
  for i in 0..<clauses.len: c[i]=as_u32(clauses[i])
  return cl_elements_gestures(events: e.as_slice().take(events.len),clauses: c.as_slice().take(clauses.len),parsed:)==expected

pub fn test_cl_elements_gestures() -> bool:
  facets fuel
  if not cl_elements_pairing(events: b"",clauses: b"x", parsed: true,expected: CL_NONE): return false
  if not cl_elements_pairing(events: b"\\x0b\\x55",clauses: b"\\x00\\x01\\x05",parsed: true,expected: 20): return false
  if not cl_elements_pairing(events: b"\\x0e",clauses: b"\\x00\\x02\\x05",parsed: true,expected: 0): return false
  if not cl_elements_pairing(events: b"\\x10",clauses: b"\\x01\\x00\\x00",parsed: false,expected: 2): return false
'''+'\n'.join(cases)+'''
  return true

fn cl_elements_render(code: u32,s: Slice[u8]) -> bool:
  facets fuel
  var text: FixedArray[u8,512]=fixed_new()
  let n=cl_elements_message(code:,tag: b"box",name: b"field",edit dst: text.as_mut_slice().take_mut(s.len))
  if n!=s.len or not text.as_slice().eq_at(0,s): return false
  return cl_elements_message(code:,tag: b"box",name: b"field",edit dst: text.as_mut_slice().take_mut(s.len-1))==CL_NONE

pub fn test_cl_elements_messages() -> bool:
  facets fuel
'''
    tests+=r"""
  var data: FixedArray[u8,512]=fixed_new()
  if cl_elements_message(code: 1,tag: b"\xff",name: b"",edit dst: data.as_mut_slice())!=CL_NONE: return false
  if cl_elements_message(code: 1,tag: b"",name: b"\xff",edit dst: data.as_mut_slice())!=CL_NONE: return false
  if cl_elements_message(code: 19,tag: b"",name: b"",edit dst: data.as_mut_slice())!=CL_NONE: return false
  if cl_elements_event(code: 31,edit dst: data.as_mut_slice())!=CL_NONE: return false
"""
    for i,name in enumerate('transformgeometry transformrelease swiperight swipeleft detentrelease heightrelease transformrelease dblclick longpress panrelease pan'.split(),20):
        tests+=f'  if cl_elements_event(code: {i},edit dst: data.as_mut_slice())!={len(name)} or not data.as_slice().eq_at(0,b"{name}"): return false\n'
        tests+=f'  if cl_elements_event(code: {i},edit dst: data.as_mut_slice().take_mut({len(name)-1}))!=CL_NONE: return false\n'
    for code,s in messages.items():
        tests+=f'  if not cl_elements_render(code: {code},s: {literal(s)}): return false\n'
    return tests+'  return true\n'
