"""The audited anchors belong only to resource.rs at the Exact3 pin."""
import re
# Line numbers are one-based. Two adjacent calls share a line.
sites = [203, 280, 292, 294, 312, 351, 425, 427, 429, 430, 498, 501, 506, 508, 511, 519, 577, 583, 608, 610, 619, 698, 820, 864, 890, 911, 915, 938, 941, 1015, 1018, 1022, 1104, 1111, 1111]

def formats(source):
    lines=source.splitlines()
    seen={}
    for line in sites:
        strings=re.findall('"([^"]*)"',lines[line-1])
        pos=seen.get(line, int(line==1015))
        seen[line]=pos+1
        value=strings[pos]
        args=list(dict.fromkeys(re.findall(r'(?<!\{)\{(\w+)\}',value)))
        assert args,(line,value)
        yield value,args

def install(body,source):
    for code,(value,args) in enumerate(formats(source)):
        pattern=r'format!\(\s*"'+re.escape(value)+r'"\s*\)'
        values=','.join('&'+name+'.to_string()' for name in args)
        call=f'fragment({code},&[{values}])?'
        body,count=re.subn(pattern,lambda m:call,body)
        assert count==1,(value,count)
    return body
