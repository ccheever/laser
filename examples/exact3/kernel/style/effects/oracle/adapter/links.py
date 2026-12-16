"""Install per-module synchronization. K updates and queries the bit."""
from pathlib import Path
import re


def install(root, forward):
    for slot,name in enumerate(('backdrop','effects','space','shadow','stroke','symbols')):
        path=root/(name+'.rs')
        s=path.read_text()
        start=s.index('static LINKED:')
        if slot!=0:
            start=s.rindex('#[cfg(target_arch = "wasm32")]',0,start)
        end=s.index(';',s.index('::new()',start))+1
        s=s[:start]+'''static LINKED: std::sync::Mutex<[u32;1]>=std::sync::Mutex::new([0]);

fn route(publish:bool)->u32 {
    laser_style::ks_fx_link('''+str(slot)+''', cfg!(target_arch = "wasm32"), publish,
                            &mut *LINKED.lock().unwrap()).unwrap()
}'''+s[end:]
        path.write_text(s)
        forward(name,[('','link()', 'route(true);')])
    forward('effects',[('','parse<T>', '''if route(false)==0 { return None }
    pick(&GRAMMARS)(css)''')])
    forward('backdrop',[
        ('impl BackdropFilter','check(','''super::fx::backdrop_linked(text, LINKED.lock().unwrap()[0])'''),
        ('impl BackdropFilter','is_none(','laser_style::ks_fx_empty(self.0.len().try_into().unwrap()).unwrap()'),
    ])
    forward('space',[
        ('impl Default for RotateAxis','default(','''let a=laser_style::ks_fx_initial_axis().unwrap();
        Self([a.xBits,a.yBits,a.zBits].map(f32::from_bits))'''),
        ('impl RotateAxis','is_3d(','laser_style::ks_fx_is_3d(self.0[0],self.0[1]).unwrap()'),
        ('impl RotateAxis','parse(','''Self::grammar(css)'''),
        ('','rotate(','''super::fx::transform(2,text,LINKED.lock().unwrap()[0],cfg!(target_arch="wasm32")).map(|v|([v[0],v[1],v[2]],v[3]))'''),
        ('','f32_row(','super::fx::value(style,value,route(false)!=0,super::stroke::parse)')
    ])
    forward('stroke',[('','parse(','grammar(text)')])
    forward('symbols',[('impl SymbolPalette','parse(','''Self::grammar(css)''')])
    for owner,kind in [('impl BoxShadows',1),('impl TextShadow',2)]:
        path=root/'shadow.rs'
        s=path.read_text()
        start=s.index('Ok(Self(super::fx::paint(',s.index(owner))
        end=s.index('\n    }',start)
        expression=s[start:end][3:-1].replace(f'super::fx::paint({kind},css)?','rows')
        s=s[:start]+f'Ok(Self::project(super::fx::paint({kind},css)?))\n    }}\n    fn project(rows: Vec<super::fx::Row>) -> Self {{\n        '+expression+s[end:]
        path.write_text(s)
        forward('shadow',[(owner,'parse(',f'let flags=LINKED.lock().unwrap()[0];\n        super::fx::shadow({kind},css,flags).map(Self::project)')])
    # Reuse the SVG owner's conversion of each six-word row. The
    # grammar choice and short-output signal come from effect_link.
    svg=(Path(__file__).resolve().parents[3]/'svg/oracle/bridge.inc').read_text()
    start=svg.index('    let mut v = Vec::with_capacity(n);',svg.index('pub fn filters('))
    projection=svg[start:svg.index('pub fn shape(',start)]
    path=root/'effects.rs'
    body=path.read_text().replace('filter: FilterList::grammar,','filter: selected_filter,')
    path.write_text(body+'''
fn selected_filter(s: &str) -> Option<FilterList> {
    use crate::svg::filter::FilterFn as F;
    let color = |word:&str| super::fx::filter_color(word);
    let flags=LINKED.lock().unwrap()[0];
    let mut data = vec![0; 24];
    let n=loop {
        let v=laser_style::ks_fx_select(flags,cfg!(target_arch = "wasm32"),0,s.as_bytes(),
                                       &mut [],&mut data,&mut []).unwrap();
        match v.status {
            0 => break v.count as usize,
            3 => {
                let more=data.len().saturating_mul(2).min(u32::MAX as usize);
                if more==data.len() { return None }
                data.resize(more,0);
            },
            _ => return None,
        }
    };
'''+projection)
