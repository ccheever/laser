"""Expose History's identity reader and writer on the existing Data codec."""
from pathlib import Path
import re
import sys


def source(core):
    text = (core/'history/types.lsrk').read_text()
    part = text[text.index('record GcHistoryIdentityRead:'):text.index('// The provider accepts')]
    none, = re.findall(r'^const GD_NONE:.*', (core/'vendor/game/data/current/text.lsrk').read_text(), re.M)
    return ('from "data_codec.lsrk" import gd_put\n' + none + '\n' +
            part.replace('record GcHistoryIdentityRead:', 'pub record GcHistoryIdentityRead:')
            .replace('@export_abi\n', ''))


if __name__ == '__main__':
    Path('identity_ops.lsrk').write_text(source(Path(sys.argv[1])))
