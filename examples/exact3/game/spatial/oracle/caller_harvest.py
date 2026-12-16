"""Attach component and answer recording to the original caller test."""
from pathlib import Path
import shutil, sys
src, dst = map(Path, sys.argv[1:])
shutil.copytree(src, dst, dirs_exist_ok=True)
p = dst/'spatial/candidates.rs'
s = p.read_text()
def insert(anchor, extra):
    global s
    assert s.count(anchor) == 1, anchor
    s = s.replace(anchor, anchor+'\n'+extra)
insert('let mut rng = Rng(19);', 'let mut trace = Vec::<u8>::new();')
insert('for _ in 0..200 {', '''
            if trace.is_empty() {
                let world = spatial::of(w);
                trace.extend((every.len() as u32).to_le_bytes());
                for &e in &every {
                    let reader = world.reader();
                    let pose = reader.get::<WorldPose>(e).unwrap().0;
                    let half = reader.get::<Extent>(e).unwrap().half;
                    let matrix = reader.get::<WorldMatrix>(e);
                    let m = matrix.as_ref().map_or([0.; 4], |m| m.0[3]);
                    for v in [e.index, e.generation, u32::from(matrix.is_some())] {
                        trace.extend(v.to_le_bytes());
                    }
                    for v in [pose.translation, pose.scale, half, Vec3::new(m[0],m[1],m[2])] {
                        for x in [v.x, v.y, v.z] { trace.extend(x.to_le_bytes()); }
                    }
                }
            }
''')
insert('assert_eq!(mine, scan, "the {k} nearest balls to {p:?}");', '''
            trace.extend((scan.len() as u32).to_le_bytes());
            for (distance, e) in scan {
                trace.extend(distance.to_le_bytes());
                trace.extend(e.index.to_le_bytes());
                trace.extend(e.generation.to_le_bytes());
            }
''')
s=s.rstrip()
assert s.endswith('});\n}')
p.write_text(s[:-1]+'    std::fs::write("balls", trace).unwrap();\n}\n')
