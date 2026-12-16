from pathlib import Path
import re
here=Path(__file__).parent

def apply(s,body):
    code=(here.parent/'color.lsrk').read_text()
    for name in ('BLACK','WHITE','TRANSPARENT'):
        value=re.search('KS_ROWS_'+name+r': u32=(\d+)',code)[1]
        s=re.sub('pub const '+name+r': Color = Color\(.*?\);',f'pub const {name}: Color = Color({value});',s)
    s=s.replace('pub const fn rgba(', 'pub fn rgba(')
    s=body(s,'rgba','Color(laser_style::ks_rows_rgba(r,g,b,a).unwrap())')
    for i,name in enumerate('rgba'):
        s=s.replace('pub const fn '+name+'(', 'pub fn '+name+'(')
        s=body(s,name,f'laser_style::ks_rows_channel(self.0,{i}).unwrap()')
    a=s.index('impl ColorValue {')
    b=s.index('/// The comma between',a)
    s=s[:a]+(here/'color.inc').read_text()+'\n'+s[b:]
    s=body(s,'top_level_comma','''let n=laser_style::ks_rows_comma(inner.as_bytes()).unwrap();
    (n!=u32::MAX).then_some(n as usize)''',indent='')
    s=body(s,'color','''let (kind,n,t)=k_value(self);
        let x=laser_style::ks_rows_color(kind,n,t).unwrap();
        match x>>32 {
            0=>Err(StyleValueError::BadColor{style}),
            1=>Ok(Color(x as u32)),
            _=>Err(StyleValueError::WrongKind{style,expected:"color"})
        }''')
    return body(s,'keyword_color','''let (kind,_,t)=k_value(self);
        match laser_style::ks_rows_keyword(style.bit(),kind,t,keyword.as_bytes()).unwrap(){
            0=>Ok(None),
            1=>self.color_value(style).map(Some),
            2=>self.color_value(style).map(Some).or_else(|_|stroke::parse(self.text(style)?)
                .map(|(_,c)|c).map_err(|reason|StyleValueError::BadTextStroke{style,reason})),
            _=>unreachable!()
        }''')
