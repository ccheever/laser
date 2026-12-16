"""Use the same value adapters as the native grammar comparison."""
from pathlib import Path
here=Path(__file__).parent

def apply(dest):
    root=dest/'kernel/style/src/svg'
    import runpy
    # In a parent join these owners run earlier in GROUPS.tsv.
    if not (root.parent/'style/calc/bridge.rs').exists():
        runpy.run_path(str(here.parents[1]/'calc/oracle/overlay.py'))['apply'](dest)
    if 'ks_platform_slot(' not in (root.parent/'style/roles.rs').read_text():
        runpy.run_path(str(here/'registry.py'))['install'](root.parent)
    (root/'session.rs').write_text((here/'adapter/session.inc').read_text())
    (root/'bridge.rs').write_text((here/'bridge.inc').read_text().replace("use exact_kernel_style::{","use crate::{"))
    def forward(file,entries,tail=''):
        p=root/(file+'.rs')
        s=p.read_text()
        for owner,name,body in entries:
            start=s.index(owner) if owner else 0
            at=s.index('fn '+name+'(',start)
            indent='    ' if owner else ''
            j=s.index('{',at)+1
            end=s.index('\n'+indent+'}',j)
            s=s[:j]+'\n'+indent+'    '+body+s[end:]
        p.write_text(s+tail)
    import runpy
    (root/'length.rs').write_text(runpy.run_path(str(here/'literals.py'))['length'](here))
    import re
    def constant(file,name):
        return re.search(r'^const '+name+r': u32=(.+)$',(here.parent/(file+'.lsrk')).read_text(),re.M)[1]
    # Keep provider types identical for downstream Rust users. Only
    # the disposable svg-parse projection changes, never the reference.
    dep=dest/'svg-parse/src'
    affine=(here.parent.parent/'vendor/svg-parse/affine.lsrk').read_text()
    identity=re.search(r'return SvgAffine\((.*?),ok: true\)',affine)[1]
    values=','.join(pair.split(':')[1] for pair in identity.split(','))
    max_count=constant('../vendor/svg-parse/transform','SVG_MAX')
    with (dep/'lib.rs').open('a') as f:
        f.write('\nuse laser_style as k;\nmod constants { pub const IDENTITY:[f32;6]=['+values+'];pub const MAX:usize='+max_count+';}\n')
    for name in ['transform','view_box']:
        (dep/(name+'.rs')).write_text((here/'adapter'/(name+'.inc')).read_text())
    # Reuse the calc owner's enum and context projections. Keep the
    # added observer local to the scratch module for Node::children.
    bridge=(here.parents[1]/'calc/oracle/bridge.rs').read_text()
    tag=bridge[bridge.index('fn tag('):bridge.index('// The host lends')]
    field=bridge[bridge.index('pub(super) fn segment_count'):bridge.index('pub(super) fn undefined')]
    ctx=bridge[bridge.index('pub(super) fn context('):bridge.index('pub(super) fn project(')]
    with (root.parent/'style/calc/mod.rs').open('a') as f:
        f.write('\nmod svg_fields { use super::*;\n'+tag+field+ctx+(here/'adapter/comparison.inc').read_text()+'\n}\npub(crate) use svg_fields::svg_projection;\n')
    trans=root/'transform.rs'
    adapter=(here/'adapter/origin.inc').read_text()
    trans.write_text(trans.read_text().split('impl Default')[0]+adapter.replace('SVG_ZERO_BITS',constant('origin_value','KS_TRANSFORM_ORIGIN_SVG')))
    (root/'paint_value.rs').write_text((here/'adapter/paint.inc').read_text())
    module=root/'mod.rs'
    code=module.read_text().replace('0x0000_00ff',constant('paint_value','KS_PAINT_BLACK')).replace('0xffff_ffff',constant('paint_value','KS_PAINT_WHITE'))
    code=code.replace('MAX: usize = 64;', 'MAX: usize = '+constant('paint_value','KS_DASH_ARRAY_MAX')+';')
    module.write_text(code+'\nmod paint_value; mod session;\n')
    forward('mod',[
        ('impl Paint {','parse','bridge::paint(css)'),
        ('impl Paint {','fallback','paint_value::fallback(self)'),
        ('impl Paint {','resolve','paint_value::resolve(self,color,dark)'),
        ('impl Default for PaintOrder','default','let [a,b,c,_]=laser_style::ks_paint_order_default().unwrap().to_le_bytes(); Self([a,b,c])'),
        ('impl MarkerRef','url','''let s=self.0.as_deref().unwrap_or("");
        let span=laser_style::ks_marker_ref_url(self.0.is_some(),s.len() as u32).unwrap();
        (span>>32==1).then(|| &s[..span as u32 as usize])'''),
        ('impl Paint {','text','''let (kind,id,color)=paint_value::project(self);
        let mut text=String::new();
        if let Some(c)=color{text=session::text(c,mode);}
        bridge::render(|dst|laser_style::ks_svg_paint_css(kind,id.as_bytes(),text.as_bytes(),dst).unwrap())'''),
        ('impl PaintOrder {','parse','bridge::order(css)'),
        ('impl PaintOrder {','css','''let [a,b,c]=self.0.map(u32::from);
        let v=laser_style::ks_svg_order_snapshot(a,b,c).unwrap();
        let text=bridge::render(|dst|laser_style::ks_svg_order_css(v.packed,dst).unwrap());
        assert!(!text.is_empty());text'''),
        ('impl MarkerRef','parse','bridge::marker(css)'),
        ('impl MarkerRef','css','bridge::render(|dst|laser_style::ks_svg_paint_css(laser_style::ks_svg_marker_snapshot(laser_style::KsMarkerRef{text:self.0.as_ref().map_or(u32::MAX,|_|0)}).unwrap(),self.0.as_deref().unwrap_or("").as_bytes(),&[],dst).unwrap())'),
        ('impl DashArray','parse','bridge::dash(css)'),
        ('impl DashArray','css','''let bits=self.0.iter().map(|x|x.to_bits()).collect::<Vec<_>>();
        bridge::render(|dst|laser_style::ks_svg_dash_css(&bits,dst).unwrap())'''),
        ('impl DashArray','pattern','bridge::pattern(self,scale)')
    ],'\nmod bridge;\n')
    (root/'filter_text.rs').write_text((here/'adapter/filter.inc').read_text())
    with (root/'mod.rs').open('a') as f: f.write('mod filter_text;\n')
    with (root.parent/'style/effects.rs').open('a') as f:
        f.write('''
pub(crate) fn svg_link_state()->(bool,bool) {
    #[cfg(target_arch="wasm32")]
    return (true,LINKED.get().is_some());
    #[cfg(not(target_arch="wasm32"))]
    (false,false)
}
''')
    forward('filter',[
        ('impl FilterList','parse','super::bridge::filter_rows(css,Some(crate::style::effects::svg_link_state()))'),
        ('impl FilterList','grammar','super::bridge::filters(css)'),
        ('impl FilterList','text','super::filter_text::text(self,mode)'),
        ('impl FilterList','is_none','laser_style::ks_filter_list_is_none(self.0.len() as u64).unwrap()'),
        ('impl FilterList','is_finite','laser_style::ks_filter_list_is_finite().unwrap()'),
    ])
    forward('path',[('','parse_d_motion','super::bridge::motion(d)')])
    (root/'geometry.rs').write_text((here/'adapter/geometry.inc').read_text())
    with (root/'mod.rs').open('a') as f: f.write('mod geometry;\n')
    forward('shape',[
        ('','geometry','super::geometry::path(node_type,props,style,vp)'),
        ('','dash_scale','super::geometry::scale(path,props)'),
        ('','ellipse','super::bridge::shape(false,cx,cy,0.,0.,rx,ry)'),
        ('','circle','super::bridge::shape(false,cx,cy,0.,0.,Some(r),Some(r))'),
        ('','rect','super::bridge::shape(true,x,y,w,h,rx,ry)'),
        ('','view_box','super::geometry::view_box(props)'),
    ])
    # Remove the old private algorithms as well. A future adapter that
    # accidentally references them must fail the overlay build.
    def remove(file,start,end):
        p=root/(file+'.rs')
        text=p.read_text()
        i=text.index(start)
        p.write_text(text[:i]+text[text.index(end,i):])
    remove('filter','/// A number or percentage argument','impl FilterList {')
    remove('filter','/// Words separated by white space','#[cfg(test)]')
    remove('mod','    fn parse_non_url(', '    /// The value as CSS reads it.')
    remove('shape','/// Negative literals are invalid','/// An ellipse as SVG')
    remove('shape','/// The cubic control distance','/// A shape node')
    p=root/'path.rs'
    text=p.read_text()
    p.write_text(text[:text.index("pub use exact_svg_parse::path::")]+"""
pub use exact_svg_parse::path::{Path,Seg};
pub fn parse_points(s:&str)->Vec<(f32,f32)>{super::bridge::points(s)}
pub fn parse_d(s:&str)->Path{parse_d_commands(s).0}
pub fn parse_d_commands(s:&str)->(Path,Vec<usize>){super::bridge::path(s,false)}
pub fn parse_d_whole(s:&str)->Option<Path>{
    let p=super::bridge::path(s,true).0;
    (!p.0.is_empty()).then_some(p)
}
pub fn parse_d_authored(s:&str)->Option<Vec<exact_svg_parse::path::AuthoredCommand>>{
    Some(super::bridge::motion(s)?.0.into_iter().map(|c|exact_svg_parse::path::AuthoredCommand{
        verb:c.verb,args:c.args
    }).collect())
}
"""+text[text.index('/// `d` as the motion'):])
