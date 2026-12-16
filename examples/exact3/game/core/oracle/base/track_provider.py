"""Project Looks' dispatch and fixed-point phase selection."""
from pathlib import Path
import sys


def source(core):
    text = (core/'looks/tracks.lsrk').read_text()
    mix = (core/'looks/dispatch.lsrk').read_text()
    return ('from "lerp.lsrk" import gm_array_f32, gm_array_u8, gm_array_q, gm_array_pose\n'
            'from "sampling.lsrk" import gc_sampling_exact_track_fraction, gc_sampling_exact_track_ease, gc_sampling_u32, gc_sampling_f32\n'
            + text[text.index('fn gc_track_value_is_finite('):text.index('record GcLooksScalarSample:')]
            + text[text.index('record GcLooksSample:'):text.index('// A scalar field is')]
            + mix[:mix.index('// Keep the prefix')]).replace('@export_abi\n', '').replace(
                'record GcLooksSample:', 'pub record GcLooksSample:').replace(
                'fn gc_track_value_is_finite(', 'pub fn gc_track_value_is_finite(')


if __name__ == '__main__':
    Path('track_ops.lsrk').write_text(source(Path(sys.argv[1])))
