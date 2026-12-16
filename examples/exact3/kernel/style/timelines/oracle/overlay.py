from pathlib import Path
import re
here=Path(__file__).parent

def literal(module, name):
    text = (here.parent / (module + '.lsrk')).read_text()
    return re.search(r'(?m)^const '+name+r': Slice\[u8\]=b("[^"]*")$', text)[1]

def apply(dest):
    root=dest/'kernel/style/src'
    for unit,src in [('time','timeline'),('scroll','timeline/scroll'),('range','timeline/range')]:
        path=root/(src+'.rs')
        original=path.read_text()
        data=(here/(unit+'.rs')).read_text()
        # Preserve the data carriers and original tests. Remove all parser bodies.
        parts=re.findall(r'(?ms)^#\[derive[^\n]+\n(?:pub (?:enum|struct) \w+ \{.*?^\}|pub struct [^\n]+;)',original)
        if unit=='time':
            head=original[:original.index('/// The rows\' grammar')]
            prefix, kind = [literal('timeline', k) for k in ('KS_TIME_CLOCK', 'KS_TIME_KIND')]
            head+=f"pub const CLOCK_FUNCTION: (&str, &str) = ({prefix}, {kind});\n"
            tail=original[original.index('#[cfg(test)]'):]
        elif unit=='scroll':
            head='use crate::generated::TimelineAxis;\nuse super::range::Offset;\n'
            tail=''
        else:
            head=original[original.index('impl RangeEdge {'):original.index('\n}',original.index('impl RangeEdge {'))+2]+'\n'
            head+="const SPELLINGS: &str = "+literal('range','KS_TIME_NAMES')+";\n"
            tail=''
        path.write_text(head+'\n'+'\n'.join(parts)+'\n'+data+'\n'+tail)
