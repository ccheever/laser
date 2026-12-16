"""Install immutable rows from K and remove the private Rust algorithms."""
from pathlib import Path
import ast, json, re
src=Path(__file__).resolve().parents[2]
def constant(module,name):
    text=(src/(module+'.lsrk')).read_text()
    return ast.literal_eval(re.search(r'^const CL_'+name+r': Slice\[u8\]=(.*)',text,re.M)[1])

def rows(raw):
    styles={0:'Width',4:'MaxWidth',88:'BorderStyleTop',43:'BorderWidthTop',
            75:'TextColor',33:'OverflowX',34:'OverflowY'}
    fields=[]
    while raw:
        i,n=raw[:2]
        fields.append('(StyleId::'+styles[i]+','+json.dumps(raw[2:2+n].decode())+')')
        raw=raw[n+2:]
    return '&['+','.join(fields)+']'

def static_rows(lower):
    for module,names in [('controls',['FULL_WIDTH','CONTAINED','PICKER_ADMISSION']),('menus',['HR'])]:
        path=lower/(module+'.rs')
        s=path.read_text()
        for name in names:
            pos=s.index(' = ',s.index('const '+name+':'))+3
            end=s.index(';\n',pos)
            raw=constant('picker' if name=='PICKER_ADMISSION' else 'bindings',module.upper()+'_'+name)
            value=json.dumps(raw.decode()) if name=='PICKER_ADMISSION' else rows(raw)
            s=s[:pos]+value+s[end:]
        path.write_text(s)

def retire(lower,replace):
    # These are private to the replaced modules. An accidental call must fail.
    for module in 'controls buttons fields menus menu_rows popover_surface alert_parts'.split():
        path=lower/(module+'.rs')
        names=re.findall(r'^(?:    )?fn (\w+)[(<]',path.read_text(),re.M)
        for name in names:
            replace(module,name,'unreachable!("retired Rust helper '+name+'")')
    static_rows(lower)
