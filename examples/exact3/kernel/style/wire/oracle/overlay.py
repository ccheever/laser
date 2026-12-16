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
        if mask.intersects(StyleMask::RESERVED){return Err(DecodeError::ReservedMaskBits)}
        Ok(mask)''')
    ]:s=replace(s,name,body,"impl<'a> Reader")
    for i,name in enumerate(('u8','u16','u32','u64')):
        s=replace(s,name,f'Ok(self.k_fields({i})?[3] as {name})')
        s=replace(s,name,f'self.k_append({i},0,[v as u64,0,0,0])','impl Writer')
    for name,body in [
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
        ('dimension','''let(t,args,_)=crate::row_json::dim(&d);
        self.k_append(5,t,args);
        if let Dimension::Compare(c)=d{c.encode(self)}'''),
        ('vec2','self.k_append(7,0,[lane(v.x),lane(v.y),0,0])'),
        ('color_value','self.k_color(10,Some(c))'),
        ('optional_color','self.k_color(11,c)'),
        ('auto_i32','self.k_append(6,n.is_some() as u32,[n.unwrap_or_default() as u32 as u64,0,0,0])'),
        ('style_mask','self.k_append(8,0,m.words)')
    ]:s=replace(s,name,body,'impl Writer')
    a=s.index('        Ok(match self.u8()?',s.index('fn timing_function('))
    b=s.index('\n    }',a)
    s=s[:a]+'''        let end=self.k_sequence(2)?;
        let result=match self.u8()? {'''+s[s.index('{',a)+1:b].rstrip()[:-1]+''';
        assert_eq!(self.position(),end);Ok(result)'''+s[b:]
    s=s.replace('let count = self.u8()?;','let end=self.k_sequence(0)?;\n        let count = self.u8()?;',1)
    s=s.replace('let transitions = Transitions(out);','assert_eq!(self.position(),end);\n        let transitions = Transitions(out);')
    a=s.index('            let property = match self.u8()?')
    b=s.index('            let duration =',a)
    s=s[:a]+'''            let property=match k::ks_wire_motion(8,self.u8()?).unwrap(){
                29=>TransitionProperty::All,30=>TransitionProperty::BorderColor,
                28=>TransitionProperty::Property(Property::D),
                i=>TransitionProperty::Property(Property::ALL[i as usize])
            };
'''+s[b:]
    s=s.replace('StepPosition::from_wire(position)\n                        .ok_or(DecodeError::UnknownStepPosition(position))?', 'StepPosition::ALL[position as usize]')
    for clause in ['if stops as usize > MAX_LINEAR_STOPS','if count as usize > MAX_TRANSITIONS']:
        a=s.index(clause)
        s=s[:a]+s[s.index('}',a)+1:]
    (home/'k_codec.rs').write_text(s+'\n'+(here/'codec.inc').read_text())
    p=home/'animation.rs'
    s=p.read_text()
    a=s.index('        let count =')
    b=s.index('        let mut out',a)
    s=s[:a]+'''        let end=self.k_sequence(1)?;
        let count=self.u8()? as usize;
'''+s[b:]
    for clause in ['if frames > MAX_KEYFRAMES','if n > MAX_VALUES']:
        a=s.index(clause)
        s=s[:a]+s[s.index('}',a)+1:]
    s=s.replace('let animations = Animations(out);','assert_eq!(self.position(),end);let animations = Animations(out);')
    s=s.replace('let paused = self.u8()? != 0;', 'let paused = laser_style::ks_wire_motion(12,self.u8()?).unwrap()!=0;')
    s=s.replace('Property::from_wire(self.u8()?).ok_or(DecodeError::BadAnimation)?','Property::ALL[self.u8()? as usize]')
    s=s.replace('p.components()', '(laser_style::ks_wire_motion(5,*p as u8).unwrap()&7) as usize')
    s=s.replace('p.is_color()', '(laser_style::ks_wire_motion(5,*p as u8).unwrap()&8)!=0')
    a=s.index('impl Writer')
    s=s[:a].replace('5,*p as','5,p as')+s[a:]
    p.write_text(s)
    p=src/'row_json.rs'
    s=p.read_text()
    fields=(here/'reference.inc').read_text()
    fields=fields[fields.index('fn f('):fields.index('fn color_fields(')].replace('fn dim(', 'pub(crate) fn dim(')
    p.write_text(s[:s.index('fn num(')]+fields+(here/'json.inc').read_text()+s[s.index('#[cfg(test)]'):])
