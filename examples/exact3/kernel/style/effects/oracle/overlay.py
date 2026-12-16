"""Forward decisions in the disposable crate, leaving all tests in place."""
from pathlib import Path
here=Path(__file__).parent

def apply(dest):
    root=dest/'kernel/style/src/style'
    (root/'fx.rs').write_text((here/'bridge.inc').read_text().replace("use exact_kernel_style::{","use crate::{"))
    (root/'effects_errors.inc').write_bytes((here/'errors.inc').read_bytes())
    with (root.parent/'style.rs').open('a') as f:f.write('\nmod fx;\n')
    def forward(file,entries):
        p=root/(file+'.rs')
        s=p.read_text()
        for owner,name,body in entries:
            start=s.index(owner) if owner else 0
            at=s.index('fn '+name,start)
            indent='    ' if owner else ''
            j=s.index('{',at)+1
            end=s.index('\n'+indent+'}',j)
            s=s[:j]+'\n'+indent+'    '+body+s[end:]
        p.write_text(s)
    forward('backdrop',[
        ('','parse(text: &str) -> Result','super::fx::backdrop(text)'),
        ('impl BackdropFilter','css(','super::fx::backdrop_css(self)'),
        ('impl BackdropFilter','is_finite(','laser_style::ks_fx_finite(&super::fx::ops(self)).unwrap()')
    ])
    forward('space',[
        ('','velocity(','''super::fx::space(1,text).map(|v|Vec2{x:v[0],y:v[1]}).ok_or(
        StyleValueError::WrongKind{style:StyleId::TranslateVelocity,expected:super::fx::ROW[0]})'''),
        ('impl RotateAxis','grammar(','super::fx::transform(3,css,LINKED.lock().unwrap()[0],cfg!(target_arch="wasm32")).map(|v|Self([v[0],v[1],v[2]]))'),
        ('impl RotateAxis','css(','super::fx::axis(self.0)'),
        ('','translate_parts(','super::fx::space(4,text).map(|v|(Vec2{x:v[0],y:v[1]},Vec2{x:v[2],y:v[3]},v[4]))'),
        ('','perspective(','super::fx::space(5,text).map(|v|v[0])'),
        ('','font_stretch(','super::fx::space(6,text).map(|v|v[0])'),
    ])
    forward('stroke',[('','grammar(','super::fx::stroke_linked(text,LINKED.lock().unwrap()[0],cfg!(target_arch="wasm32"))')])
    forward('symbols',[
        ('impl SymbolPalette','grammar(','Some(Self(super::fx::session(4,css,LINKED.lock().unwrap()[0],cfg!(target_arch="wasm32")).ok()?.into_iter().map(|v|v.1.unwrap()).collect()))'),
        ('impl SymbolPalette','text(','super::fx::text(4,self.0.iter().map(|c|([0;5],Some(*c))),mode)')
    ])
    forward('shadow',[
        ('impl BoxShadows','check(','''Ok(Self(super::fx::paint(1,css)?.into_iter().map(|(v,color)|BoxShadow{
            color:color.unwrap(),offset:Vec2{x:f32::from_bits(v[1]),y:f32::from_bits(v[2])},
            blur:f32::from_bits(v[3]),spread:f32::from_bits(v[4]),inset:v[0]!=0}).collect()))'''),
        ('impl TextShadow','check(','''Ok(Self(super::fx::paint(2,css)?.first().map(|(v,c)|GlyphShadow{
            color:*c,offset:Vec2{x:f32::from_bits(v[1]),y:f32::from_bits(v[2])},blur:f32::from_bits(v[3])})))'''),
        ('impl BoxShadows','text(','''super::fx::text(1,self.0.iter().map(|s|([s.inset as u32,s.offset.x.to_bits(),s.offset.y.to_bits(),
            s.blur.to_bits(),s.spread.to_bits()],Some(s.color))),mode)'''),
        ('impl TextShadow','text(','''super::fx::text(2,self.0.iter().map(|s|([0,s.offset.x.to_bits(),s.offset.y.to_bits(),
            s.blur.to_bits(),0],s.color)),mode)''')
    ])
    def widths(env):
        cell,scale=('env.cell_borders','env.border_scale') if env else ('false','None::<f32>')
        return '''let scale='''+scale+''';
        let sides=[(self.border_style_top,self.border_width_top),(self.border_style_right,self.border_width_right),
                   (self.border_style_bottom,self.border_width_bottom),(self.border_style_left,self.border_width_left)];
        let raw=scale.map(f32::to_bits);
        let mut dst=[0;4];
        assert!(laser_style::ks_fx_widths(&sides.map(|s|style_tag(s.0)), &sides.map(|s|s.1.to_bits()),
            '''+cell+''',raw.as_slice(),&mut dst).unwrap());
        dst.map(f32::from_bits)'''
    forward('border',[
        ('impl StyleProps','border_widths(',widths(False)),
        ('impl StyleProps','border_widths_in(',widths(True)),
        ('impl StyleProps','border_colors(','''let sides=[
            (self.border_style_top, self.border_color_top),
            (self.border_style_right, self.border_color_right),
            (self.border_style_bottom, self.border_color_bottom),
            (self.border_style_left, self.border_color_left)];
        std::array::from_fn(|i|paint_side(sides[i].0,i as u32,sides[i].1,current))'''),
        ('','shade(', 'paint_side(BorderStyle::Inset,u32::from(!shadowed),Some(value),value)'),
        ('','inset_color(','Color(laser_style::ks_fx_shade(color.map_or(0,|c|c.0),color.is_some(),shadowed).unwrap())'),
        ('','inset_shade(','inset_color(Some(c),shadowed)')
    ])
    path=root/'border.rs'
    s=path.read_text()
    # Remove dead Rust algorithms from the overlay.
    path.write_text(s[:s.index("/// `color_utils::")]+'\n'+
                    (here/'adapter/border.inc').read_text()+'\n'+s[s.index('#[cfg(test)]'):])
    import runpy
    runpy.run_path(str(here/'adapter/links.py'))['install'](root,forward)
    # Leave only the K route for the private grammars in this copy.
    for name,start,end in [
        ('backdrop','const EXPECTED:', '#[cfg(test)]'),
        ('space','/// An axis on its own:',"/// `translate`'s x, y and z"),
        ('shadow','fn one_shadow(', '/// CSS `text-shadow`'),
        ('shadow',"/// The value's tokens:",'#[cfg(test)]'),
    ]:
        path=root/(name+'.rs')
        s=path.read_text()
        path.write_text(s[:s.index(start)]+s[s.index(end,s.index(start)):])
