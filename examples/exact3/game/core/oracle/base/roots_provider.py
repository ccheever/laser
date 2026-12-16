"""Publish the frozen capture and the History operations sharing its pin table."""
from pathlib import Path
import re
import sys


def source(core):
    text=(core/'types.lsrk').read_text()
    control=(core/'history/control.lsrk').read_text()
    history=(core/'history/checkpoints.lsrk').read_text()
    declarations=[]
    for name in ('GcClock','GcIdentity','GcLifetime','GcHandle','GcSpan','GcCapture','GcTick'):
        body,=re.findall(r'^record '+name+r':\n(?:\t.*\n)+',text,re.M)
        declarations.append('pub '+body)
    for name in ('GC_HISTORY_NONE','GC_HISTORY_OK','GC_HISTORY_FOREIGN','GC_HISTORY_FULL'):
        line,=re.findall('^const '+name+r':.*$',control,re.M)
        declarations.append(line+'\n')
    for name,src in [('gc_history_whole',control),('gc_history_issue',(core/'history/types.lsrk').read_text())]:
        body,=re.findall(r'^((?:pub )?fn '+name+r'\(.*\n(?:\t.*\n)+)',src,re.M)
        declarations.append(body)
    declarations.append(history[:history.index('// Queue alone')])
    body,=re.findall(r'^fn gc_checkpoint_open\(.*\n(?:\t.*\n)+',history,re.M)
    declarations.append(body)
    return re.sub(r'^(record |fn )', r'pub \1','\n'.join(declarations),flags=re.M)


if __name__ == '__main__':
    Path('root_ops.lsrk').write_text(source(Path(sys.argv[1])))
