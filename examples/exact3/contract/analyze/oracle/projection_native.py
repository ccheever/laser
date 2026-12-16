from projections import source,wasm,Path,os,tempfile,subprocess
from native import native

def tests(root):
    def literal(s):
        return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(s))+'"'
    body=source(root)
    for i,line in enumerate((root/'oracle/projection.vec').read_text().splitlines()):
        mode,p,cells,ranges,edges,text,y=line.split(':')
        body+=f'\npub fn test_projection_{i}() -> bool:\n'
        for name,values in [('p',p),('cells',cells),('ranges',ranges),('edges',edges)]:
            ns=values.split(',') if values else []
            kind='u64' if name=='cells' else 'u32'
            body+=f'  var {name}: FixedArray[{kind}, {max(1,len(ns))}]=fixed_new()\n'
            for j,n in enumerate(ns):
                body+=f'  {name}[{j}]={n}\n'
        body+=f'''  var w: FixedArray[u32, 256]=fixed_new()
  var dst: FixedArray[u8, 512]=fixed_new()
  let n=cp_project(mode: {mode}, p: p.as_slice(), cells: cells.as_slice(), ranges: ranges.as_slice(), edges: edges.as_slice(), text: {literal(text)}, edit w: w.as_mut_slice(), edit dst: dst.as_mut_slice())
  let expected={literal(y)}
  if n!=expected.len: return false
  for j in 0..<n:
    if dst[j]!=expected[j]: return false
  return true
'''
    return body+'''
pub fn test_span_boundary() -> bool:
  var w: FixedArray[u32, 12]=fixed_new()
  if cp_intern(line: 1, col: 2, end_col: 3, source: 4, edit w: w.as_mut_slice())!=0: return false
  if cp_intern(line: 1, col: 2, end_col: 3, source: 4, edit w: w.as_mut_slice())!=0: return false
  return cp_intern(line: 1, col: 2, end_col: 3, source: 6, edit w: w.as_mut_slice())==0xffffffff
'''

def check(run,root,d,laser):
    (d/'projection_tests.lsrk').write_text(tests(root))
    native(run,laser,d,'projection_tests.lsrk','projection-tests.log',61)

if __name__=='__main__':
    def invoke(_, *cmd,cwd,**opts):
        return subprocess.check_output(cmd,cwd=cwd,text=True)
    with tempfile.TemporaryDirectory() as work:
        check(invoke,Path.cwd(),Path(work),os.environ['LASER'])
