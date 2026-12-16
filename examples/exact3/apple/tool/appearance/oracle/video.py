"""Read the actual fit calls and append probes to the original Swift assertions."""
from pathlib import Path
import json, platform, re
from check import run, rust, work

def video():
    test=(rust/'apple/tool/tests/video_object_fit.rs').read_text()
    src=(rust/'apple/video/VideoView.swift').read_text()
    required=test.split('for required in [')[1].split('] {')[0]
    forbidden=test.split('!video.contains(')[1].split('"),')[0]+'"'
    (work/'needles.in').write_text('&['+required+forbidden+']')
    if platform.system()!='Darwin':
        return None
    helper=src.split('  static func videoLayerLayout(')[1].split('\n  private func updateVideoLayout()')[0]
    probe=test.split('r#"import AVFoundation')[1].split('"#')[0]
    probe='import AVFoundation'+probe.replace('{{','{').replace('}}','}').replace('{helper}',helper)
    probe+='''
func log(_ fit: UInt32, _ box: CGRect, _ size: CGSize) {
  let (r, g) = Helper.videoLayerLayout(fit: fit, bounds: box, presentationSize: size)
  let code = g == .resize ? 1 : (g == .resizeAspect ? 2 : 3)
  let values = [box.origin.x,box.origin.y,box.width,box.height,size.width,size.height,
                r.origin.x,r.origin.y,r.width,r.height]
  print(fit, values.map { String(Double($0).bitPattern) }.joined(separator:" "), code)
}
'''
    calls=re.findall(r'let \w+ = Helper.videoLayerLayout\(fit: (\d+), bounds: box, presentationSize: (.+)\n',probe)
    assert calls
    for fit,size in calls:
        probe+=f'log({fit},box,{size[:-1]})\n'
    probe+='''
for fit: UInt32 in [0,1,2,3,4,5,6,UInt32.max] {
  for size in [CGSize(width:320,height:180), CGSize(width:320,height:181),
               CGSize(width:321,height:180), CGSize(width:1,height:0),
               CGSize(width:-1,height:7), CGSize(width:0,height:1),
               CGSize(width:1,height:CGFloat.infinity), CGSize(width:CGFloat.infinity,height:1),
               CGSize(width:1,height:-1), CGSize(width:1,height:1)] {
    log(fit,CGRect(x:3.25,y:-4.75,width:320,height:180),size)
  }
}
var seed: UInt32 = 771
for _ in 0..<24 {
  seed = seed &* 1664525 &+ 1013904223
  log(4 + seed%2,box,CGSize(width:Int(seed%640),height:Int((seed>>16)%360)))
}
'''
    (work/'video.swift').write_text(probe)
    run(['xcrun','swiftc','-module-cache-path',str(work/'swift-cache'),'video.swift','-o','video'])
    rows=run(['./video'])[0].splitlines()
    assert rows.pop(0)=='OK_VIDEO_FIT' and len(rows)>=len(calls)
    return [['video',*map(int,r.split())] for r in rows]

def video_check(row):
    _,fit,*values=row
    gravity=values.pop()
    params=', '.join(f'{k}: f64_from_bits({n})' for k,n in zip('x y w h iw ih'.split(), values))
    check=' and '.join(f'rect[{i}]=={n}' for i,n in enumerate(values[6:]))
    return ('\tvar rect: FixedArray[u64,4]=fixed_new()\n'+
            f'\tif at_appearance_video(fit: {fit}, {params}, edit frame: rect.as_mut_slice())!={gravity}: return false\n'+
            '\treturn '+check+'\n')
