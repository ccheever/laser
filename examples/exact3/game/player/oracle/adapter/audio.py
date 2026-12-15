"""Join the audio lane once for the integrated ABI, sharing one data module."""
from pathlib import Path
import os,re
v=Path('vendor/audio')
def audio_source(port):
    text=(v/'vendor/data/text.lsrk').read_text()
    text=text[:text.index('@export_abi\npub fn gd_utf8')]+text[text.index('fn gd_digits'):]
    files=['vendor/data/codec.lsrk','vendor/math/types.lsrk','vendor/math/shader_fns.lsrk','vendor/math/shaders/expand.lsrk']
    return '\n'.join([port,text,*[(v/f).read_text() for f in files],Path('definitions.lsrk').read_text(),
                    *[(v/f).read_text() for f in (v/'modules').read_text().split()]])
