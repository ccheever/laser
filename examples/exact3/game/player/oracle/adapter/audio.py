"""Use Audio's prepare order, sharing one copy of the data and UTF-8 helpers."""
from pathlib import Path
v=Path('vendor/audio')

def audio_source(port):
    text=(v/'vendor/data/text.lsrk').read_text()
    text=text[:text.index('const GD_NONE')]+text[text.index('@export_abi\npub fn gd_text'):]
    prefix=Path('vendor/base/text.lsrk').read_text().split('@export_abi\npub fn base_scalar')[0]
    number=(v/'vendor/base/003/number.lsrk').read_text().split('\n',1)[1]
    number=number[:number.index('@export_abi\npub fn base_digits')]+number[number.index('// Compare numerator plus upper margin'):]
    files=['vendor/data/codec.lsrk','vendor/math/types.lsrk','vendor/math/shader_fns.lsrk',
           'vendor/math/shaders/expand.lsrk','vendor/base/003/fields.lsrk']
    # Core's float sampler is used by Audio. Exclude the separate colour and WGSL APIs.
    core=(v/'vendor/core/motion/sampling.lsrk').read_text()
    core=core[:core.index('pub fn gc_sampling_exact_colour_weight')]+core[core.index('pub fn gc_sampling_exact_track_started'):core.index('pub fn gc_sampling_exact_track_colour')]
    core=core.replace('@export_abi\n','')
    return '\n'.join([port,prefix,text,*[(v/f).read_text() for f in files],number,
                      (v/'sampling.lsrk').read_text(),core,
                      *[(v/f).read_text() for f in (v/'modules').read_text().split()]])
