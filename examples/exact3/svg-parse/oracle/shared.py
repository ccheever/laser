"""Build a downstream consumer with the same Rust vectors as the local replay."""
from pathlib import Path
import re
import shutil
import sys

d = Path(sys.argv[1])
out = d / 'consumer'
out.mkdir(exist_ok=True)
# Reproduce both profiles independently of the compiling host, then use the
# same rule as the runtime library. Only vendored files enter this build.
for module in (d / 'published').rglob('*.lsrk'):
    committed = Path('shared') / module.relative_to(d / 'published')
    assert module.read_bytes() == committed.read_bytes(), f'stale module {committed}'
assert Path('shared/libm-LICENSE.txt').read_bytes() == Path('vendor/base/libm/libm-LICENSE.txt').read_bytes()
for module in Path('shared').glob('*.lsrk'):
    shutil.copyfile(module, out / module.name)
profile = Path('shared/svg_profile.lsrk')
if 'const COLOR_RIGHT_TIE: bool=true' in (d / 'svg.lsrk').read_text():
    profile = Path('shared/x86_64/svg_profile.lsrk')
    shutil.copyfile(profile, out / profile.name)

# Keep the original replay bodies and the Rust-produced expected bytes.
# Paint, wire IDs and the combined length/packed-colour helper need other APIs.
replay = Path('oracle/replay.lsrk').read_text().split('\n\n')
omit = ('svg_replay_paint', 'svg_replay_long', 'svg_replay_ids', 'svg_replay_scalar')
helpers = [s for s in replay if not any(s.startswith('fn '+name+'(') for name in omit)]
vectors = (d / 'vectors.lsrk').read_text().strip().split('\n\n')
cases = [s for s in vectors if not any('return '+name+'(' in s for name in omit)]
assert len(cases) >= 245
imports = ('from "svg_core.lsrk" import svg_polyline, svg_parse_points, svg_view_box_transform, '
           'svg_equal\n')
tests = Path('oracle/shared_tests.lsrk').read_text()
source = imports + tests + '\nconst SVG_BAD: u32=0xffffffff\n\n' + '\n\n'.join(helpers + cases) + '\n'
(out / 'client.lsrk').write_text(source)
print(f'{len(cases)} imported Rust vectors, {tests.count("fn test_svg_")} storage tests, {profile}')
