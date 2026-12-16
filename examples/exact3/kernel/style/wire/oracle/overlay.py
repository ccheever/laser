"""Route only the disposable integration workspace to K."""
from pathlib import Path
here=Path(__file__).resolve().parent

def replace(s,name,body,after=''):
    a=s.index('fn '+name+'(',s.index(after))
    i=s.index('{',a)+1
    j=s.index('\n    }',i)
    return s[:i]+'\n        '+body+s[j:]

def apply(dest):
    src=dest/'kernel/style/src'
    home=src/'wire'
    module=home/'mod.rs'
    module.write_text(module.read_text().replace('pub mod codec;','#[path="k_codec.rs"] pub mod codec;'))
    s=(home/'codec.rs').read_text()
    for name,body in [
        ("tracks_for_style","""let d=self.k_fields(18)?;
        let t=GridTracks::parse_wire(self.k_text(d[4]));
        if !k::ks_wire_grid_accept(false,false,t.is_some(),false,false).unwrap(){return Err(DecodeError::InvalidGridTrack)}
        Ok(t.unwrap())"""),
        ("placement_for_style","self.k_placement(false)"),
        ("placement","self.k_placement(true)"),
        ('bytes','''let end=k::ks_wire_take(self.pos as u64,self.bytes.len() as u64,n as u64).unwrap();
        if end==u64::MAX{return Err(DecodeError::Truncated{needed:n,available:self.remaining()})}
        let chunk=&self.bytes[self.pos..end as usize];self.pos=end as usize;Ok(chunk)'''),
        ('align8','self.bytes(k::ks_wire_pad(self.pos as u64).unwrap() as usize).map(drop)'),
        ('string','let d=self.k_fields(9)?; Ok(self.k_text(d[4]))'),
        ('line_height','''use crate::style::LineHeight::*;
        let d=self.k_fields(4)?; Ok(match d[2]{0=>Normal,1=>Number(single(d[3])),2=>Length(single(d[3])),_=>unreachable!()})'''),
        ('dimension',(here/'dim.inc').read_text().strip()),
        ('vec2','let d=self.k_fields(7)?;Ok(Vec2{x:single(d[3]),y:single(d[4])})'),
        ('color_value','Ok(self.k_color(10)?.unwrap())'),
        ('optional_color','self.k_color(11)'),
        ('auto_i32','let d=self.k_fields(6)?;Ok((d[2]!=0).then_some(d[3] as i32))'),
        ('style_mask','''let d=self.k_fields(8)?;
        let mask=StyleMask{words:d[3..].try_into().unwrap()};
        if !k::ks_reader_style_mask(&mask.words,&StyleMask::RESERVED.words).unwrap(){return Err(DecodeError::ReservedMaskBits)}
        Ok(mask)''')
    ]:s=replace(s,name,body,"impl<'a> Reader")
    for i,name in enumerate(('u8','u16','u32','u64')):
        s=replace(s,name,f'Ok(self.k_fields({i})?[3] as {name})')
        s=replace(s,name,f'self.k_append({i},0,[v as u64,0,0,0])','impl Writer')
    for op,name in enumerate(("i16","i32","i64","f32","f64","color"),12):
        cast=f"self.k_fields({op})?[3]"
        bits="v as u64"
        if name=="color":
            cast=f"Color({cast} as u32)"
            bits="c.0 as u64"
        elif name.startswith("f"):
            cast=f"{name}::from_bits({cast} as u{name[1:]})"
            bits="v.to_bits() as u64"
        else: cast+=f" as {name}"
        s=replace(s,name,"Ok("+cast+")","impl<'a> Reader")
        s=replace(s,name,f"self.k_append({op},0,[{bits},0,0,0])","impl Writer")
    for name,body in [
        ('tracks','self.k_grid(false,t.css())'),
        ('placement','self.k_grid(true,&p.css())'),
        ('bytes','''for part in b.chunks(u32::MAX as usize){
            let start=self.buf.len();
            self.buf.resize(start+part.len(),0);
            assert_eq!(k::ks_wire_buffer(0,0,0,0,part,&mut self.buf[start..]).unwrap() as usize,part.len())
        }'''),
        ('pad8','''let base=self.buf.len() & !7;
        let pos=self.buf.len()-base;
        if pos!=0 {
            self.buf.resize(base+8,0);
            assert_eq!(k::ks_wire_buffer(1,pos as u32,0,0,&[],&mut self.buf[base..]).unwrap(),8)
        }'''),
        ('put_u32_at','assert_eq!(k::ks_wire_buffer(2,4,0,v,&[],&mut self.buf[pos..pos+4]).unwrap(),4)'),
        ('string','self.k_append(9,0,[s.len() as u64,0,0,0]);self.bytes(s.as_bytes())'),
        ('line_height','''use crate::style::LineHeight::*;
        let (tag,n)=match value{Normal=>(0,0.),Number(v)=>(1,v),Length(v)=>(2,v)};
        self.k_append(4,tag,[lane(n),0,0,0])'''),
        ('dimension','''let(t,kind,args)=crate::row_json::dimension(&d);
        let mut bytes=[0;9];
        let n=k::ks_writer_dimension(t,kind,&args,&mut bytes).unwrap();
        assert_ne!(n,0);self.bytes(&bytes[..n as usize]);
        if let Dimension::Compare(c)=d{c.encode(self)}'''),
        ('vec2','self.k_append(7,0,[lane(v.x),lane(v.y),0,0])'),
        ('color_value','self.k_color(10,Some(c))'),
        ('optional_color','self.k_color(11,c)'),
        ('auto_i32','self.k_append(6,n.is_some() as u32,[n.unwrap_or_default() as u32 as u64,0,0,0])'),
        ('style_mask','self.k_append(8,0,m.words)')
    ]:s=replace(s,name,body,'impl Writer')
    # All motion methods are provided by the conversion bridge. Keep
    # the original public Rust surface and the original test modules.
    for start,end in [('    /// Read a timing function','    /// Read the style mask'),
                      ('    /// Append a timing function','    /// Append a grid placement')]:
        a=s.index(start)
        s=s[:a]+s[s.index(end,a):]
    (home/'k_codec.rs').write_text(s+'\n'+(here/'codec.inc').read_text())
    (home/'animation.rs').write_text((here/'adapter/motion.inc').read_text())
    p=src/'row_json.rs'
    s=p.read_text()
    p.write_text(s[:s.index('fn num(')]+(here/'json.inc').read_text()+s[s.index('#[cfg(test)]'):])
    profiles=src/"style/profiled.rs"
    with profiles.open('a') as f:
        f.write("""
pub(crate) fn wire_profiles()->Vec<u8>{
    DECLARED.with(|d|d.borrow().iter().flat_map(|(s,_,_)|
        (s.len() as u32).to_le_bytes().into_iter().chain(s.bytes())).collect())
}
""")
    # Borrow the tree only after calc's canonical validation. The same
    # registration supplies encode, CSS, and subsequent value reads.
    bridge=src/"style/calc/bridge.rs"
    if bridge.exists():
        body=bridge.read_text()
        if "ks_calc_hold(&pairs, &mut data)" in body:
            bridge.write_text(body.replace("ks_calc_hold(&pairs, &mut data)","ks_wire_comparison(&pairs, &mut data)"))
