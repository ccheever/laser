from pathlib import Path
import shutil

def install(root,integrated):
    here=Path(__file__).parent
    shutil.copy(here/'errors.inc',root/'examples/effects_errors.inc')
    path=root/'src/style'
    # Read the thread-local presentation flag without changing its lifetime.
    with (path/'roles.rs').open('a') as f:
        f.write('\n#[doc(hidden)] pub fn ks_fx_live()->bool { LIVE_PROPERTIES.with(|l|l.get()) }\n')
    # Exercise exactly the cfg-gated function table on the native runner.
    web=(path/'effects.rs').read_text()
    web=web.replace('cfg!(target_arch = "wasm32")','true')
    web=web.replace('target_arch = "wasm32"','all()')
    (path/'fx_web.rs').write_text(web)
    s=(path/'border.rs').read_text()
    if integrated:
        components='assert!(laser_style::ks_fx_wide(shadowed,&mut c).unwrap());'
    else:
        a=s.index('let mut c = w.linear_srgb();')+len('let mut c = w.linear_srgb();')
        b=s.index('exact_color::Wide {',a)
        components=s[a:b]
    with (path.parent/'style.rs').open('a') as f:
        f.write('\n#[doc(hidden)] pub mod fx_web;\n')
        f.write('#[doc(hidden)] pub fn ks_fx_components(mut c:[f64;3],shadowed:bool)->[f64;3]{\n'+components+'c\n}\n')
    # Log real color requests and replies in the fixed-vector example.
    # The observer returns the unmodified option and is off otherwise.
    import re
    pattern=r'ColorValue::parse_light_dark\((\w+)\)\s*\.or_else\(\|\| Color::parse\(\1\).map\(ColorValue::Fixed\)\)'
    if integrated:
        p=path/'fx.rs'
        text=p.read_text()
        marker='reply = request_color(v.payload, word);'
        assert text.count(marker)==1
        p.write_text(text.replace(marker,marker+'''
                if v.payload==2 || reply.is_some() {
                    reply=super::fx_observe(word,reply);
                }'''))
        return
    for name in ['shadow','stroke','symbols']:
        p=path/(name+'.rs')
        text,count=re.subn(pattern,r'super::fx_observe(\1,\g<0>)',p.read_text())
        assert count==(2 if name=='shadow' else 1),name
        p.write_text(text)
