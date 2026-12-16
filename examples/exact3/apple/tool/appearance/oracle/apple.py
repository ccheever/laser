"""Build the original Swift probes up to the simulator acquisition boundary."""
from check import work,rust,run
import re, os, platform, json

def probes():
    if platform.system()!='Darwin': return None,{'simulator':'requires Xcode'}
    tests=rust/'apple/tool/tests'
    core=(tests/'coretext_measure_parity.rs').read_text()
    solid=(tests/'appearance/solid_direct_corner_radius.rs').read_text()
    dir=work/'probes'
    dir.mkdir(exist_ok=True)
    parts=['use std::{fs,path::{Path,PathBuf},process::Command};',
           core[core.index('fn extract_swift_function'):core.index('struct SimulatorLease')],
           solid[solid.index('fn sim_target'):solid.index('#[test]')], 'fn main(){',
           'let applier=fs::read_to_string("Applier.swift").unwrap();',
           'fs::write("clamp.swift",extract_swift_function(&applier,"func clampBaseline(")).unwrap();']
    for i,case in enumerate(core.split('#[test]')[1:]):
        start=case.index('let measure_fn =')
        test=case[start:case.index('let Some(sim)')]
        test=test.replace('let tmp = tempfile::tempdir().expect("tempdir");',
                          f'let tmp=Path::new("parity{i}");fs::create_dir_all(tmp).unwrap();')
        parts.append(test.replace('tmp.path()','tmp'))
    parts.extend(['let tmp=Path::new(".");',
                  solid[solid.index('let style_path ='):solid.index('let sim = Simulator::fresh_named')]
                  .replace('tmp.path()','tmp'),
                  '}'])
    parts.insert(-2,'let style_src=fs::read_to_string("original.swift").unwrap();')
    for src,dst in [('Applier.swift','Applier.swift'),('Style.swift','original.swift')]:
        (dir/dst).write_bytes((rust/'apple/swift'/src).read_bytes())
    (dir/'compile.rs').write_text('\n'.join(parts))
    env=dict(os.environ,CLANG_MODULE_CACHE_PATH=str(work/'clang-cache'),SWIFT_MODULECACHE_PATH=str(work/'swift-cache'))
    run(['rustc','--edition=2021','compile.rs'],dir,env)
    run(['./compile'],dir,env)
    programs=[f'parity{i}/parity_sim' for i in range(len(core.split('#[test]'))-1)]
    programs+=['solid_direct_corner_radius','solid_direct_corner_radius_seed']
    assert all((dir/p).stat().st_size>0 for p in programs)
    clamp=(dir/'clamp.swift').read_text()
    # Use the condition expressions verbatim from the fixture Swift. Replace
    # the layer reads by borrowed scalar observations, with no UIKit calls.
    checks=re.findall(r'check\(\s*(box.layer.cornerRadius [^,]+),',solid)
    assert len(checks)==4
    comparisons=[]
    for i,expr in enumerate(checks):
        expr=expr.replace('box.layer.cornerRadius',f'values[{i}]').replace('box.layer.cornerCurve == .circular','circular')
        comparisons.append(f'if !({expr}) {{ return {i+1} }}')
    script='import Foundation\n'+clamp+'\nfunc radius(_ values:[Int], _ circular: Bool)->Int {\n'+'\n'.join(comparisons)+'''
      return 0
    }
    for b:Double in [0,-0.0,-1,0.5,9.999999,10,12,.nan,.infinity,-.infinity,1e100] {
      for h:Float in [-0.0,0,-1,1,10,.nan,.infinity] {
        print("clamp",b.bitPattern,h.bitPattern,clampBaseline(CGFloat(b),height:h).bitPattern)
      }
    }
    for bits in 0..<32 {
      let values=[16,0,16,0].enumerated().map{ ($0.element + ((bits >> $0.offset) & 1)) }
      let circular = bits<16
      print("radius",values.map{String($0)}.joined(separator:" "),circular ? 1 : 0,radius(values,circular))
    }
    '''
    (dir/'observations.swift').write_text(script)
    run(['xcrun','swiftc','observations.swift','-o','observe'],dir,env)
    rows=[]
    for line in run(['./observe'],dir)[0].splitlines():
        kind,*words=line.split()
        rows.append([kind,*map(int,words)])
    return rows,dict(compiled=programs,observations=len(rows),command='rustc --edition=2021 compile.rs && ./compile && xcrun swiftc observations.swift -o observe && ./observe',simulator='not run, no isolated lease')

if __name__=='__main__':
    data,info=probes()
    print(info)
    if data: (work/'observations.json').write_text(json.dumps(data))

def hit_probe():
    # Keep the fixture's own C, Swift, compiler arguments and ad-hoc signing.
    # The cut is immediately before creating the Simulator product and lease.
    from check import tree
    original=(rust/'apple/tool/tests/appearance.rs').read_text()
    start=original.index('    let dir = root()',original.index('fn scene_content_hit_testing_on_routes_and_sheets'))
    body=original[start:original.index('    let product = build::Product',start)]
    assert 'Simulator::' not in body and 'run_swift(' in body
    path=tree/'apple/tool/examples/appearance_hit.rs'
    path.write_text('use exact_apple_tool::{root,Result}; use std::fs;\nfn main() -> Result<()> {\n'+
                    body+'assert!(executable.is_file());\nOk(())\n}\n')
    cmd='cargo run --offline --locked -p exact-apple-tool --example appearance_hit'
    run(cmd.split(),tree)
    return dict(command=cmd,compiled='HitProbe.app/HitProbe',simulator='not run')
