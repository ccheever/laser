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
        ('impl BackdropFilter','check(','''if route(false)==0 {
            return Err("`backdrop-filter` is not linked into this artifact (LLP 1053.000 §2)")
        }
        parse(text)'''),
        ('impl BackdropFilter','is_none(','laser_style::ks_fx_empty(self.0.len().try_into().unwrap()).unwrap()'),
    ])
    forward('space',[
        ('impl Default for RotateAxis','default(','''let a=laser_style::ks_fx_initial_axis().unwrap();
        Self([a.xBits,a.yBits,a.zBits].map(f32::from_bits))'''),
        ('impl RotateAxis','is_3d(','laser_style::ks_fx_is_3d(self.0[0],self.0[1]).unwrap()'),
        ('impl RotateAxis','parse(','''if route(false)==0 {return None}
        Self::grammar(css)'''),
        ('','rotate(','''if route(false)==0 {return None}
    super::fx::space(2,text).map(|v|([v[0],v[1],v[2]],v[3]))'''),
        ('','f32_row(','super::fx::value(style,value,route(false)!=0,super::stroke::parse)')
    ])
    forward('stroke',[('','parse(','''if route(false)==0 {
        return Err("`-webkit-text-stroke` is not linked into this artifact")
    }
    grammar(text)''')])
    forward('symbols',[('impl SymbolPalette','parse(','''if route(false)==0 {return None}
        Self::grammar(css)''')])
    for owner,kind in [('impl BoxShadows',1),('impl TextShadow',2)]:
        path=root/'shadow.rs'
        s=path.read_text()
        start=s.index('Ok(Self(super::fx::paint(',s.index(owner))
        end=s.index('\n    }',start)
        expression=s[start:end][3:-1].replace(f'super::fx::paint({kind},css)?','rows')
        s=s[:start]+f'Ok(Self::project(super::fx::paint({kind},css)?))\n    }}\n    fn project(rows: Vec<super::fx::Row>) -> Self {{\n        '+expression+s[end:]
        path.write_text(s)
        forward('shadow',[(owner,'parse(',f'let flags=LINKED.lock().unwrap()[0];\n        super::fx::shadow({kind},css,flags).map(Self::project)')])
