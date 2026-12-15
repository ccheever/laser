"""Instrument the test caller in scratch. The reference library stays intact."""
from pathlib import Path
import sys
src=Path(sys.argv[1]).read_text()
src=src.replace('encode_exm1(', 'capture_encode(').replace('mix_pre_clamp(', 'capture_mix(')
src=src.replace('assert_eq!(q.cursor_frame(), 868);','record_queue("loop",&q,&out); assert_eq!(q.cursor_frame(), 868);')
for q,dst in [('q','out'),('q_wrap','out_wrap'),('q2','out2'),('q3','out3')]:
    call=f'{q}.render_add(2, 1.0, &mut {dst});'
    assert call in src
    src=src.replace(call,call+f' record_queue("{q}",&{q},&{dst});')
src=src.replace('assert_eq!(sched.active_layers(), 1);','write_samples("scheduler",&pcm); assert_eq!(sched.active_layers(), 1);')
src=src.replace('assert_eq!(n, BLOCK_FRAMES);','write_samples("decoded",&block0); assert_eq!(n, BLOCK_FRAMES);')
print(src)
print(Path(__file__).with_name('capture.rs').read_text())
