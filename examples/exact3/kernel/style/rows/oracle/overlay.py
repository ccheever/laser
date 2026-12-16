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
        if name=='css':
            import json,re
            names=re.search(r'KS_ROWS_EDGES: Slice\[u8\]=b"([^"]+)"',(here.parent/'output.lsrk').read_text())[1]
            code=code.replace("K_EDGE_NAMES",",".join(map(json.dumps,names.split("|"))))
        p.write_text(prefix+code+'\n'+tail)
    p=src/'style.rs'
    s=p.read_text()
    s=body(s,'admitted','laser_style::ks_rows_intrinsic(style.bit()).unwrap()')
    s=body(s,'is_finite','''let (tag,[a,b,_,_],_)=crate::row_json::dim(self);
        laser_style::ks_rows_dim(tag,a as u32,b as u32,false).unwrap()&1!=0''')
    s=body(s,'has_percent','''let (tag,[a,b,_,_],_)=crate::row_json::dim(self);
        let tree=matches!(self,Dimension::Compare(c) if c.has_percent());
        laser_style::ks_rows_dim(tag,a as u32,b as u32,tree).unwrap()&2!=0''')
    s=body(s,'at_basis','''let resolved=self.resolve(env);
        let (tag,[a,b,_,_],_)=crate::row_json::dim(&resolved);
        let tree=if let Dimension::Compare(c)=&resolved{c.wide(env,Some(basis as f64)).unwrap_or(0.)}else{0.};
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
    s=body(s,'auto_i32','''match self{
            Self::Auto=>Ok(None),
            Self::Text(s)=>match laser_style::ks_rows_auto(s.as_bytes()).unwrap(){
                u64::MAX=>Err(StyleValueError::WrongKind{style,expected:"integer or auto"}),
                4294967296=>Ok(None),n=>Ok(Some(n as i32))
            },
            _=>self.int(style,i32::MIN as f64,i32::MAX as f64).map(|n|Some(n as i32))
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
    p.write_text(s)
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

    # The environment adapter still passes an environment to flattened.
    # Bridge the two revisions only in the temporary integration crate.
    bridge=src/'style/calc/bridge.rs'
    if bridge.exists() and 'fn flattened(n: &Node)' in bridge.read_text():
        for module in ('env','cells'):
            target=src/'style'/(module+'.rs')
            text=target.read_text()
            if 'super::calc::bridge::flattened(' in text and ('flattened(n, None)' in text or 'Some(env),\n            );' in text):
                target.write_text(text.replace('super::calc::bridge::flattened(', 'super::calc::bridge::rows_projection('))
        with bridge.open('a') as out:
            out.write("""
pub(crate) fn rows_projection(n:&Node, env:Option<&Env>)->Vec<u64>{
    let mut tree=flattened(n);
    if let Some(e)=env {
        let f=fields(e,k::ks_calc_dependencies(&tree).unwrap(),true);
        if !f.is_empty(){assert_eq!(k::ks_calc_resolve(&mut tree,&f).unwrap(),1)}
    }
    tree
}
""")
