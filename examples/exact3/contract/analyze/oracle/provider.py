"""Run the published pair as imports from an independent K root."""
import hashlib
import json
import shutil

def consumer(root, d, laser, cases, literal, run):
    dest = d/'provider'
    run(2, 'python3', '-B', root/'shared/vendor.py', dest)
    assert (dest/'ca_engine.lsrk').read_bytes() == (d/'ca.lsrk').read_bytes()
    api = (root/'shared/analysis.lsrk').read_bytes()
    assert api == (dest/'analysis.lsrk').read_bytes()
    shutil.copyfile(root/'oracle/consumer.lsrk', dest/'consumer.lsrk')
    run(2, laser, 'build', 'consumer.lsrk', '--release', '--lean',
        '--target=wasm32', '--wasm-export', 'laser_consume',
        '--wasm-export', 'laser_compact_fixture', '-o', 'wrapper.wasm',
        cwd=dest, log='provider-build.log')
    results = json.loads(run(2, 'node', root/'oracle/consumer.js', d/'vectors', cwd=dest))
    inputs = [(x,y) for op,x,y in cases if op=='7']
    assert sum(results[k] for k in ('success','errors','panic')) == len(inputs)
    cli = [(x,y) for x,y in inputs if b'__AssertHost_Counter' in bytes.fromhex(x)]
    assert len(cli) == results['wrappers'] == 3
    with (dest/'use.lsrk').open('w') as f:
        f.write('from "analysis.lsrk" import CaAnalysis, ca_analyze_wrapper, ca_wrapper_messages\n')
        for i,(x,y) in enumerate(cli):
            f.write(f"""
pub fn test_cli_{i}() -> bool:
  facets no_gc, fuel
  var w: FixedArray[u32, {len(x)}]=fixed_new()
  var d: FixedArray[u8, {max(4096,len(y)//2)}]=fixed_new()
  let r=ca_analyze_wrapper(checked: {literal(x)}, edit work: w.as_mut_slice(), edit diagnostics: d.as_mut_slice())
  let expected={literal(y)}
  if r.status!={int(bool(y))} or r.bytes!=expected.len: return false
  for j in 0..<expected.len:
    if d[j]!=expected[j]: return false
  let size=ca_wrapper_messages(result: CaAnalysis(status: r.status, bytes: r.bytes), edit diagnostics: d.as_mut_slice())
  if r.status==0: return size==0xffffffff
  return size>0 and size<r.bytes
""")
    msg = run(2, laser, 'test', 'use.lsrk', '--target=native64', cwd=dest, log='provider-test.log')
    assert '3/3 passed' in msg
    results.update(native=len(cli), api_sha256=hashlib.sha256(api).hexdigest())
    return results
