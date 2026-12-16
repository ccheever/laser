from pathlib import Path
here=Path(__file__).parent

def body(s,head,code):
    start=s.index(head)
    indent=s[s.rfind('\n',0,start)+1:start]
    assert not indent.strip(),indent
    i=s.index('{',start)+1
    j=s.index('\n'+indent+'}',i)
    return s[:i]+'\n'+code+s[j:]

def apply(dest):
    root=dest/'kernel/style/src/style'
    p=root/'intern.rs'
    s=p.read_text()
    a=s.index('        t.next =')
    b=s.index('        let value = Arc::new',a)
    s=s[:a]+'''        t.next = laser_style::ks_calc_next(t.next as u64,usize::BITS==64).unwrap() as usize;
        assert_ne!(t.next,0,"calculation handle space");
'''+s[b:]
    a=s.index('        if t.keys\n')
    b=s.index('        t.ids.remove(&self.id);',a)+len('        t.ids.remove(&self.id);')
    p.write_text(s[:a]+'''        let token=t.keys.get(&self.key).map_or(0,|v| v.as_ptr() as usize as u64);
        let flags=laser_style::ks_calc_unlink(token,self as *const Self as usize as u64).unwrap();
        if flags&2!=0 {t.keys.remove(&self.key);}
        if flags&1!=0 {t.ids.remove(&self.id);}'''+s[b:])
    root=root/'calc'
    for name in ['bridge.rs','owner.rs']:
        (root/name).write_text((here/name).read_text())
    p=root/'mod.rs'
    s=p.read_text().replace('mod owner;', 'pub(crate) mod bridge;\nmod owner;')
    for mod in ['parse','wire']:
        s=s.replace(f'mod {mod};',f'#[path="k_{mod}.rs"] mod {mod};')
    s=body(s,'pub fn parse(name:', '''        let unit=laser_style::ks_calc_unit(name.as_bytes()).unwrap();
        Self::ALL.get(unit.checked_sub(13)? as usize).copied()''')
    s=body(s,'pub fn value(&self, env: &Env, basis: Option<f64>', '        bridge::value(self,env,basis)')
    s=body(s,'pub fn narrow(v:', '    f32::from_bits(laser_style::ks_style_calc_narrow(v.to_bits()).unwrap())')
    p.write_text(s)
    s=(root/'parse.rs').read_text()
    s=body(s,'fn number(text:', '''    let mut result=[0];
    let end=laser_style::ks_calc_number(text.as_bytes(),&mut result).unwrap();
    (end!=0).then(||(f64::from_bits(result[0]),end as usize))''')
    (root/'k_parse.rs').write_text(s)
    s=(root/'wire.rs').read_text()
    s=body(s,'pub(super) fn encode(', '    super::bridge::encode(entry,w)')
    s=s[:s.index("/// `rem`'s unit tag")]+s[s.index('/// Read an entry'):]
    s=s.replace('    let mut nodes = 0;\n','').replace('node(r, 0, &mut nodes)','super::bridge::scan(r)')
    s=body(s,'pub(super) fn within_author_limits(', '    super::bridge::limits(tree)')
    (root/'k_wire.rs').write_text(s[:s.index('/// The values `n` holds')])
    p=root/'text.rs'
    s=body(p.read_text(),'fn value(v:', '''    let mut b=[0;384];
    let n=laser_style::ks_calc_literal(v.to_bits(),unit.name().as_bytes(),&mut b).unwrap();
    out.push_str(std::str::from_utf8(&b[..n as usize]).unwrap());''')
    s=body(s,'pub(super) fn math_function(', '    super::bridge::css(root,out)')
    s=body(s,'pub(super) fn env(', '    super::bridge::css(&Node::Env(term),out)')
    p.write_text(s[:s.index("/// A function's arguments")]+s[s.index('/// `env()` without'):])
    p=root/'simplify.rs'
    s=p.read_text()
    a=s.index('    let mut out:',s.index('fn min_max('))
    s=s[:a]+'    let mut out=super::bridge::fold(if max {7} else {6},children);\n'+s[s.index('    if out.len()',a):]
    a=s.index('    let mut out:',s.index('fn sum('))
    s=s[:a]+'    let mut out=super::bridge::fold(2,flat);\n'+s[s.index('    if out.len()',a):]
    s=body(s,'pub(super) fn sort(', '    super::bridge::fold(3,children)')
    p.write_text(s.replace('    Node::Sum(sort(out))','    Node::Sum(out)'))
    p=root/'substitute.rs'
    s=body(p.read_text(),'pub(super) fn value(','''    let (tag,p,x)=match d.resolve(env) {
        Dimension::Points(v)=>(0,0.0,v),
        Dimension::Percent(v)=>(1,v,0.0),
        Dimension::Calc(p,x)=>(2,p,x),
        Dimension::Compare(c)=>return c.wide(env,basis),
        _=>return None,
    };
    let mut bits=[0];
    laser_style::ks_calc_sub_value(tag,p.to_bits(),x.to_bits(),basis.is_some(),
        basis.unwrap_or_default().to_bits(),&mut bits).unwrap().then(||f64::from_bits(bits[0]))''')
    p.write_text(s)
