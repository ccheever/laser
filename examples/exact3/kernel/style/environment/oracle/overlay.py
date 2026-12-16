from pathlib import Path
import re

def apply(dest):
    root=dest/"kernel/style/src/style"
    here=Path(__file__).parent
    p=root/"cells.rs"
    c=p.read_text()
    units=(here.parent/'units.lsrk').read_text()
    names=dict(re.findall(r'^const KS_CELL_(\w+): [^=]+=b?(.+)$',units,re.M))
    constants=''.join(f'pub const {key}: f32 = f32::from_bits({names[key]});\n'
                      for key in ('COLUMN','ROW'))
    constants+='const EXPECTED: [&str;3] = ['+','.join(names[k] for k in ('LENGTH','PIXELS','SIGN'))+'];\n'
    p.write_text(c[:c.index("/// One column")]+constants+(here/"cells.rs").read_text()+"\n"+c[c.index("#[cfg(test)]"):])
    p=root/"env.rs"
    c=p.read_text()
    c=c[:c.index("struct Hooks")]+"pub const ENV_NAMES"+c.split("pub const ENV_NAMES",1)[1]
    c=c[:c.index("/// A controller region")]+(here/"env.rs").read_text()+"\n"+c[c.index("/// A calculation's CSS text"):]
    def method(impl,sig,body):
        nonlocal c
        pos=c.index("impl "+impl+" {")
        start=c.index("{",c.index("pub fn "+sig+"(",pos))+1
        end=c.index("\n    }",start)
        c=c[:start]+"\n        "+body+c[end:]
    for ty,func in [("SegmentVar","segment_var"),("TitleBarVar","title_bar_var"),("Edge","edge")]:
        method(ty,"from_name",f"Self::ALL.get(k::ks_{func}_from_name(name.as_bytes()).unwrap() as usize).copied()")
    method("Region","from_name","let n=k::ks_region_from_name(name.as_bytes()).unwrap(); Some((*Self::ALL.get((n>>8) as usize)?,*Edge::ALL.get((n&255) as usize)?))")
    for ty,func in [("SegmentVar","segment_var"),("TitleBarVar","title_bar_var")]:
        method(ty,"of",f"f32::from_bits(k::ks_{func}_of(self as u32,rectangle(rect)).unwrap())")
    method("Rect","is_finite","k::ks_rect_is_finite(rectangle(self)).unwrap()")
    method("Env","segments_consistent","k::ks_env_segments_consistent(self.cols.into(),self.rows.into(),u32::try_from(self.segments.len()).unwrap_or(u32::MAX)).unwrap()")
    method("Env","segment","self.segments.get(k::ks_env_segment(self.cols.into(),self.rows.into(),u32::try_from(self.segments.len()).unwrap_or(u32::MAX),x.into(),y.into()).unwrap() as usize)")
    p.write_text(c)
    c=c.replace('pub const fn new(', 'pub fn new(')
    method('Rect','new','let r=k::ks_rect_new(x.to_bits(),y.to_bits(),width.to_bits(),height.to_bits()).unwrap();rect_from(&[r.xBits,r.yBits,r.widthBits,r.heightBits])')
    for sig,action in {
        'new':'unpack_env(k::ks_env_new(top.to_bits(),right.to_bits(),bottom.to_bits(),left.to_bits()).unwrap(),&[0;HEAD],None)',
        'inset':'read(self,0,edge)',
        'root_inset':'read(self,1,edge)',
        'local_inset':'read(self,2,edge)',
        'region_inset':'read(self,3+region as u32,edge)',
        'titlebar':'let (h,w)=snapshot(self);let v=k::ks_env_titlebar(&h,&w,var as u32).unwrap();(v>>32==0).then(||f32::from_bits(v as u32))',
        'is_finite':'let (h,w)=snapshot(self);k::ks_env_is_finite(&h,&w).unwrap()',
        'with_segments':'replace(self,0,cols.into(),rows.into(),&segments.into_iter().flat_map(rect_words).collect::<Vec<_>>())',
        'with_cell_borders':'replace(self,1,on.into(),0,&[])',
        'with_cell_spaces':'replace(self,2,on.into(),0,&[])',
        'with_screen':'replace(self,3,0,0,&screen.into_iter().flat_map(|(x,y)|[x.to_bits(),y.to_bits()]).collect::<Vec<_>>())',
        'with_regions':'replace(self,4,0,0,&regions.into_iter().flatten().flatten().map(f32::to_bits).collect::<Vec<_>>())',
        'with_titlebar_area':'replace(self,5,0,0,&area.into_iter().flat_map(rect_words).collect::<Vec<_>>())',
        'with_insets':'replace(self,6,0,0,&[top,right,bottom,left].map(f32::to_bits))',
        'with_viewport':'let (a,x)=axes(offer.width);let (b,y)=axes(offer.height);replace(self,7,a|b<<1,0,&[x,y])',
    }.items():
        method('Env',sig,action)
    p.write_text(c+'\n'+(here/'snapshot.rs').read_text())
    c=p.read_text()
    c=c[:c.index("/// Whether a process stops")]+c[c.index("const HEAD:"):]
    names=(here.parent/'names.lsrk').read_text()
    values=dict(re.findall(r'^const KS_EN_(\w+): [^=]+=b?(.+)$',names,re.M))
    limit=values.pop('LIMIT')
    c=re.sub(r'pub const MAX_INDEX: u8 = \d+;',f'pub const MAX_INDEX: u8 = {limit};',c)
    c=re.sub(r'pub const PREFIX: &\x27static str = .*?;',f"pub const PREFIX: &'static str = {values['PREFIX']};",c)
    c+='\nconst LABELS: &[&str]=&['+','.join(values.values())+'];\n'
    families=['SAFE','FOLD']+['REGION_'+str(i) for i in range(5)]+['PREFIX']
    kinds=['CSS']*2+['EXACT']*5+['OVERLAY']
    constants='pub const ENV_NAMES: [(&str,&str);8]=['+','.join(f'({values[x]},{values[y]})' for x,y in zip(families,kinds))+'];\n'
    constants+=f'pub const LOCAL_PREFIX:&str={values["LOCAL"]};\npub const KEYBOARD_BOTTOM:&str={values["KEY"]};\n'
    c=c[:c.index("pub const ENV_NAMES")]+constants+c[c.index("use laser_style as k;"):]
    for group,ty in enumerate(('Edge','Region','SegmentVar','TitleBarVar')):
        method(ty,'from_index',f'Self::ALL.get(k::ks_env_ordinal({group},i.into()).unwrap() as usize).copied()')
        method(ty,'prefix' if group==1 else 'name',f'label({group},self as u32)')
    method('EnvRefusal','reason','label(4,self as u32)')
    p.write_text(c)
    c=c[:c.index("/// A calculation's CSS text")]+c[c.index('/// Whether a style reads'):]
    p.write_text(c)
    c=c[:c.index("/// Whether a style reads")]+c[c.index('impl Env {',c.index("/// Whether a style reads")):]
    p.write_text(c)
