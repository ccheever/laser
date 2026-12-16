"""Verify that the staged declarations are selected verbatim from the web provider."""
from pathlib import Path
def web_slots_module():
    web=Path('vendor/web')
    source=(web/'A/heads.lsrk').read_text()
    begin=source.index('@export_abi\npub fn sw_slots_length(')
    end=source.index('\n\n',begin)
    consts=[]
    for file,name in [('types','SW_VERSION'),('A/format','SW_UNSUPPORTED'),('A/heads','SW_BAD_LENGTH')]:
        line,=[s for s in (web/(file+'.lsrk')).read_text().splitlines() if s.startswith('const '+name+':')]
        consts.append(line)
    return '\n'.join(consts)+'\n\n'+source[begin:end]+'\n'


assert Path("shared/sw_length.lsrk").read_text()==web_slots_module()
