"""Use stock stage functions verbatim and inject packets at the device seam."""
import os
from pathlib import Path
post=Path(os.environ['RUST_TREE'])/'game/post'
s=(post/'src/lib.rs').read_text()
print('use exact_game_core::data;')
print(s[s.index('const PARAMETERS:'):s.index('struct Active {')])
s=(post/'examples/lit_wasm.rs').read_text()
print('fn frame_stream(frames: Vec<Vec<u8>>)->Vec<u8> {')
print('    let mut bytes = Vec::new();\n    for frame in frames {')
print(s[s.index('        bytes.extend('):s.index('    Box::leak(')])
print('    out\n}')
