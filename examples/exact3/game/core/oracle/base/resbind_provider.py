"""Use Game Data's id operation from the same prelude as the flat join."""
from pathlib import Path
import sys


def source(core):
    text = (core/'vendor/game/data/digest.lsrk').read_text()
    fn = text[text.index('pub fn gd_fnv1a('):]
    fnv = text[text.index('pub fn gd_fnv('):text.index('pub fn gd_digest(')]
    directory = (core/'world/directory.lsrk').read_text()
    return (fnv + fn[:fn.index('\n\n')] + '\n' + directory.replace(
        '@export_abi\n', '').replace('record GcResourceBinding:', 'pub record GcResourceBinding:'))


if __name__ == '__main__':
    Path('resbind_ops.lsrk').write_text(source(Path(sys.argv[1])))
