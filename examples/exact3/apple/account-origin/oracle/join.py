"""Use the same private declarations as auth/oauth. Keep source files intact."""
import re
from pathlib import Path

def join(root,verify):
    parts=[]
    selected={
        'origin':{'gr_ipv6_text','gr_ipv4_url','gr_puny_digit','gr_label_ascii',
                  'gr_domain','gr_host_bytes','gr_puny_payload'},
        'record':{'oa_digits'}, 'number':{'base_digits'}, 'fields':set(),
        'sha256':{'gr_HEX'},
        'codec':{'gr_number','gr_utf8_put'},
    }
    for p in sorted((root/'vendor').rglob('*.lsrk')):
        rel=p.relative_to(root/'vendor')
        if verify and rel.parts[0]!='base': assert p.read_bytes()==(root.parent.parent/rel).read_bytes(),rel
        text=p.read_text()
        if p.stem=='config':
            a=text.index('@export_abi\npub fn oa_open'); b=text.index('@export_abi\npub fn oa_endpoints'); c=text.index('@export_abi\npub fn oa_query_room')
            text=text[:a]+text[b:c]
        if p.stem in selected:
            defs=re.split(r'(?m)(?=^(?:pub )?(?:fn|const) )',text)
            text=''.join(d for d in defs if (m:=re.match(r'(?:pub )?(?:fn|const) (\w+)',d)) and m[1] in selected[p.stem])
        text=re.sub(r'(?m)^from .*\n','',text)
        if text: parts.append(re.sub(r'(?m)^(  )+',lambda m:'\t'*(len(m[0])//2),text))
    return '\n'.join(parts+[p.read_text() for p in sorted(root.glob('*.lsrk'))])
