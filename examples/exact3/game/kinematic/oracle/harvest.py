"""Extract the crate's original scene setups and simple literal constructors."""
import os,re
from pathlib import Path
root=Path(os.environ['RUST_TREE'],'game/kinematic/tests')
s=Path(os.environ['S'])
walk=(root/'kinematic/walking.rs').read_text()
pairs=(root/'kinematic/pairs.rs').read_text()
setup=walk[walk.index('/// Where each course'):walk.index('/// A course walked')]
scene=pairs[pairs.index('fn at('):pairs.index('fn pairs(')]
types=(root/'kinematic/main.rs').read_text()
types=types[types.index('pub struct Two;'):types.index('/// Holds the key')]
constructors=sorted(set(re.findall(r'Character::new\(([0-9.]+), ([0-9.]+)\)', '\n'.join(x.read_text() for x in root.rglob('*.rs')))))
(s/'fixture.rs').write_text(types+setup+scene+'\nconst CASES:&[(f32,f32)]=&['+','.join(f'({a},{b})' for a,b in constructors)+'];\n')
bench=(root.parent/'examples/kinematic_bench.rs').read_text()
turn=bench[bench.index('        let turn ='):bench.index('        std::hint::black_box(walk')]
motion=bench[bench.index('Vec3::new(turn,'):].split(')')[0]+')'
with (s/'fixture.rs').open('a') as f:
    f.write('fn bench_motion(i:u32)->Vec3 {\n'+turn+motion+'\n}\n')
ride=(root/'kinematic/riding.rs').read_text()
(s/'riding.rs').write_text(ride[ride.index('pub struct Riders;'):ride.index('/// What the platform')])
