"""Keep the original test modules in the disposable integration workspace."""
from pathlib import Path
here=Path(__file__).resolve().parent

def body(s,name,replacement,start='',indent='    '):
    begin=s.index('{',s.index('fn '+name+'(',s.index(start)))+1
    end=s.index('\n'+indent+'}',begin)
    return s[:begin]+'\n'+indent+'    '+replacement+s[end:]

def apply(dest):
    src=dest/'kernel/style/src'
    for name in ['sides','css','finite']:
        p=src/'style'/(name+'.rs')
        s=p.read_text()
        prefix=s[:s.index("/// The shorthands")]+'pub use crate::generated::FAMILIES;\n' if name=='sides' else ''
        tail=s[s.index('#[cfg(test)]'):] if '#[cfg(test)]' in s else ''
        code=(here/(name+'.inc')).read_text()
        if name=='finite':
            code+='\n'+(here/'children.inc').read_text()
            for item in ('range','scroll'):
                target=src/'timeline'/(item+'.rs')
                target.write_text(target.read_text().replace("    fn words(&self)", "    pub(crate) fn words(&self)"))
        if name=='css':
            import json,re
            names=re.search(r'KS_ROWS_EDGES: Slice\[u8\]=b"([^"]+)"',(here.parent/'output.lsrk').read_text())[1]
            code=code.replace("K_EDGE_NAMES",",".join(map(json.dumps,names.split("|"))))
        p.write_text(prefix+code+'\n'+tail)
    bridge=src/'style/calc/bridge.rs'
    bridge.write_text(bridge.read_text().replace("pub(super) fn fields(", "pub(crate) fn fields(").replace("pub(super) fn context(", "pub(crate) fn context("))
    p=src/'style.rs'
    s=p.read_text()
    s=body(s,'admitted','laser_style::ks_rows_intrinsic(style.bit()).unwrap()')
    s=body(s,'is_finite','''let (tag,[a,b,_,_],_)=crate::row_json::dim(self);
        laser_style::ks_rows_dim(tag,a as u32,b as u32,false).unwrap()&1!=0''')
    s=body(s,'has_percent','''let (tag,[a,b,_,_],_)=crate::row_json::dim(self);
        let tree=matches!(self,Dimension::Compare(c) if k_tree(c,0,None,None).0==3);
        laser_style::ks_rows_dim(tag,a as u32,b as u32,tree).unwrap()&2!=0''')
    s=body(s,'at_basis','''let resolved=self.resolve(env);
        let (tag,[a,b,_,_],_)=crate::row_json::dim(&resolved);
        let tree=if let Dimension::Compare(c)=&resolved{let (status,bits)=k_tree(c,2,Some(env),Some(basis as f64));
            if status==1{f64::from_bits(bits)}else{0.}}else{0.};
        f32::from_bits(laser_style::ks_rows_basis(tag,a as u32,b as u32,basis,tree.to_bits()).unwrap())''')
    s=body(s,'lp_is_zero','''let (tag,[a,b,_,_],_)=crate::row_json::dim(&self.resolve(env));
        laser_style::ks_rows_dim(tag,a as u32,b as u32,false).unwrap()&4!=0''')
    a=s.index('impl LineHeight {')
    b=s.index('\n}',a)+2
    s=s[:a]+(here/'height.inc').read_text()+s[b:]
    s=body(s,'text_unsets','''let text=metrics::text(t).unwrap_or(t);
        laser_style::ks_rows_unsets(style.bit(),StyleMask::INHERITED.has(style),text.as_bytes()).unwrap()''')
    s=body(s,'line_height','''let (kind,n,text)=k_value(self);
        let v=laser_style::ks_rows_line(kind,n,text).unwrap();
        let number=f32::from_bits(v as u32);
        match v>>32{
            0=>Ok(LineHeight::Normal),1=>Ok(LineHeight::Number(number)),2=>Ok(LineHeight::Length(number)),
            _=>Err(StyleValueError::WrongKind{style,expected:"nonnegative finite number, px, rem or em length, or normal (percent unsupported)"})
        }''')
    s=body(s,'int','''let (kind,n,_)=k_value(self);
        let mut result=[0];
        match laser_style::ks_rows_integer(kind,n,min,max,&mut result).unwrap(){
            0=>Ok(result[0] as i64),1=>Err(StyleValueError::WrongKind{style,expected:"integer"}),
            2=>Err(StyleValueError::OutOfRange{style}),_=>unreachable!()
        }''')
    s=body(s,'absolute_length','''let result=laser_style::ks_rows_absolute(token.as_bytes()).unwrap();
    let n=f32::from_bits(result as u32);
    match result>>32{1=>Some(Dimension::Points(n)),2=>Some(Dimension::Percent(n)),_=>None}''',indent='')
    s=body(s,'takes_text','''use crate::generated::StyleCodec;
    let codec=match style.codec(){StyleCodec::F32=>1,StyleCodec::U16=>2,StyleCodec::U32=>3,StyleCodec::I32=>4,_=>0};
    laser_style::ks_rows_takes(style.bit(),codec).unwrap()''',indent='')
    import runpy
    s=runpy.run_path(str(here/"color.py"))["apply"](s,body)
    s=runpy.run_path(str(here/"values.py"))["apply"](s,body)
    a=s.index("pub fn set_grid_dynamic(")
    b=s.index("impl StyleProps {",a)
    p.write_text(s[:a]+(here/"grid.inc").read_text()+"\n"+s[b:])
    with (src/"wire/k_codec.rs").open("a") as out:
        out.write("""
impl Reader<'_>{
    pub(crate) fn rows_input(&self)->&[u8]{
        &self.bytes[self.pos..][..self.remaining().min(MAX_STRING_BYTES as usize+4)]
    }
}
""")
    # The build still writes the exact production schema for byte comparison.
    # Only the separately compiled copy requests K's ordered traversal.
    p=src.parent/'k_build/mask_overlay.rs'
    s=p.read_text()
    p.write_text(s.replace('    text\n}', '''    let from="match self.mask.iter().find(|&id| !self.get(id).is_finite()) { Some(id) => Err(id), None => Ok(()) }";
    assert!(text.contains(from));
    text.push_str("pub const FAMILIES:[[StyleId;4];10]=[");
    for i in 0..40 {
        if i%4==0 {text.push('[');}
        let id=laser_style::ks_rows_family(i).unwrap();
        text.push_str(&format!("StyleId::ALL[{id}],"));
        if i%4==3 {text.push_str("],");}
    }
    text.push_str("];");
    text.replace(from, "self.k_check_finite()")
}''',1))
