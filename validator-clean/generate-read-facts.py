"""Check retention of every target load against actual typed source code."""
# @ref LLP 0002.003#34-producers — bounded kernel facts for read-access retention.
from pathlib import Path
header = '-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.\nset_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n'
for first in range(0, 141, 16):
    lines = ['import SClean.ReadShape', '', 'namespace SClean.ReadShapeFacts', header]
    for index in range(first, min(first + 16, 141)):
        lines.append(f'theorem chunk_{index:03} : ReadShape.blockCheck {index} = true := by decide +kernel')
    lines += ['', 'end SClean.ReadShapeFacts', '']
    Path(f'SClean/ReadShapeFacts{first // 16:02}.lean').write_text('\n'.join(lines))
