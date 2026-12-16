import os
import subprocess
import sys
from pathlib import Path
import re
import shutil

here = Path(__file__).resolve().parents[2]


def adapter():
    text = (here/'oracle/adapter/numbers.rs').read_text()
    source = (here/'numbers.lsrk').read_text()
    for name, ty in [('Tick', 'u64'), ('Player', 'u8')]:
        s = name.lower()
        inline = re.search(rf'const GC_{s.upper()}_INLINE: bool=(true|false)', source)[1]
        text += f"""
number!({name}, {ty}, Gc{name}, gc_data_encode_{s}, gc_data_decode_{s},
        gc_data_shape_{s}, gc_integration_cmp_{s}, gc_integration_default_{s}, {inline});
"""
    return text


def stage(game, work):
    root = work/'integrated'
    # Reuse the lead's standalone World chance and compact section bridge.
    shutil.copyfile(work/'integration.lsrk', work/'gc.lsrk')
    subprocess.run([sys.executable, here.parent/'oracle/adapter/overlay.py', work],
                   env=dict(os.environ, RUST_TREE=str(game.parent)), check=True)
    src = root/'game/core/src'
    path = src/'lib.rs'
    text = path.read_text()
    appended = text.index('#[allow(unsafe_code, unused_imports, dead_code)]\nmod gc {')
    text = text[:appended] + 'use gc_root as gc;\n'
    text = text[:text.index('macro_rules! number')] + adapter() + text[text.index('/// The workspace'):]
    shader = 'math::shader_text!(math::mix::TEXT, sampling::TEXT)'
    assert text.count(shader) == 1
    shutil.copyfile(work/'track.wgsl', src/'track.wgsl')
    path.write_text(text.replace(shader, 'include_str!("track.wgsl")'))
    return root/'game'
