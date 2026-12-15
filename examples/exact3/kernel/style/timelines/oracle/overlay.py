from pathlib import Path
import re
here=Path(__file__).parent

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
            head+=re.search(r'(?m)^pub const CLOCK_FUNCTION:.*',original)[0]+'\n'
            tail=original[original.index('#[cfg(test)]'):]
        elif unit=='scroll':
            head='use crate::generated::TimelineAxis;\nuse super::range::Offset;\n'
            tail=''
        else:
            head=original[original.index('impl RangeEdge {'):original.index('\n}',original.index('impl RangeEdge {'))+2]+'\n'
            head+=original[original.index('impl RangeName {'):original.index('    fn parse(token',original.index('impl RangeName {'))]+'}\n'
            tail=''
        path.write_text(head+'\n'+'\n'.join(parts)+'\n'+data+'\n'+tail)
