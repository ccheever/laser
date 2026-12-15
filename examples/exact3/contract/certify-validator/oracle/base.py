"""Join the string reader from the unchanged, numbered Base sources."""
from pathlib import Path

def reader(root):
    modules={'text':['base_scalar','base_validate'], 'radix':['base_nibble','base_hex4'],
             'json':['base_unit'], 'ignore':['base_skip_digits','base_skip_number']}
    parts=[]
    for mod,names in modules.items():
        source=(root/'vendor/base/004'/(mod+'.lsrk')).read_text()
        for name in names:
            start=source.index('fn '+name+'(')
            parts.append(source[start:source.index('\n\n',start)])
    return '\n\n'.join(parts)+'\n'
