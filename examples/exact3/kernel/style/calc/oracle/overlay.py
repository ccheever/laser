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
    p.write_text((here/'intern.inc').read_text()+'\n'+s[s.index('#[cfg(test)]\nmod tests'):])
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
    s=s.replace("    Tree(Node),","    Tree(bridge::Held),")
    s=s.replace("Entry::Tree(tree))","Entry::Tree(bridge::Held::new(tree)))")
    s=s.replace("fn tree<T>(&self, f: impl FnOnce(&Node)", "fn tree<T>(&self, f: impl FnOnce(&bridge::Held)")
    s=s.replace("Entry::Tree(t) => Some(t),","Entry::Tree(t) => Some(t.node()),")
    s=s.replace("Entry::Tree(t) => text::math_function(t, out)", "Entry::Tree(t) => bridge::print_words(t.words(), out)")
    s=s.replace("self.tree(|t| t.value(env, basis))","self.tree(|t| bridge::project(t.words(),t.flags,env,basis))")
    s=body(s,'pub(crate) fn decode_font(', '        wire::checked_tree(r, if id==StyleId::LineHeight { 2 } else { 1 }).map(Self::intern)')
    s=body(s,'pub fn from_css(', '        bridge::parsed(text,8).ok().map(Self::intern)')
    s=body(s,'pub fn narrow(v:', '    f32::from_bits(laser_style::ks_style_calc_narrow(v.to_bits()).unwrap())')
    s=s[:s.index('/// A simplified tree as the dimension')]+"""pub(crate) fn dimension(tree: Node)->Dimension {bridge::compact(tree)}

"""+s[s.index('/// A bare `env()`'):]
    s=body(s,'fn font_operands(','''        let flags=bridge::flags(self);
        flags&24==0 && (id!=StyleId::LineHeight || flags&1==0)''')
    s=body(s,'pub(crate) fn is_length_percentage(', '        self.tree(|n|n.flags&28==0).unwrap_or(false)')
    s=body(s,'pub fn reads_local(','''        self.with(|e|match e{
            Entry::Tree(n)=>n.flags&0xf00!=0,
            Entry::Text{text,..}=>laser_style::ks_calc_local_text(text.as_bytes(),4).unwrap(),
        })''')
    s=body(s,'pub fn reads_local_edge(','''        self.with(|e|match e{
            Entry::Tree(n)=>n.flags&(256<<edge as u32)!=0,
            Entry::Text{text,..}=>laser_style::ks_calc_local_text(text.as_bytes(),edge as u32).unwrap(),
        })''')
    s=body(s,'pub fn localized(', '        self.tree(|n|bridge::localized(n,env)).flatten()')
    s=body(s,'pub fn reads_rem(', '        self.tree(|n|n.flags&2!=0).unwrap_or(false)')
    s=body(s,'pub fn has_percent(', '        self.tree(|n|n.flags&1!=0).unwrap_or(false)')
    a=s.index('        self.tree(|t| {',s.index('pub fn reads('))
    s=s[:a]+'        self.tree(|t|t.flags&(4096<<edge as u32)!=0)\n'+s[s.index('        .unwrap_or_else',a):]
    a=s.index("                let value = match parse::is_keyword")
    b=s.index("\n            }",a)
    s=s[:a]+"                bridge::convert(row,text)"+s[b:]
    s=body(s,"pub(crate) fn undefined(", """        self.tree(|t| bridge::undefined(t,env)).unwrap_or_else(|| {
            self.substituted(env).is_none_or(|d| d.undefined_segment(env))
        })""")
    p.write_text(s)
    s=(root/'parse.rs').read_text()
    s=body(s,'fn number(text:', '''    let mut result=[0];
    let end=laser_style::ks_calc_number(text.as_bytes(),&mut result).unwrap();
    (end!=0).then(||(f64::from_bits(result[0]),end as usize))''')
    prefix=s[:s.index("/// Why parsing stopped.")]
    prefix=prefix[:prefix.index('use cssparser')] +prefix[prefix.index('/// Why a length text'):]
    number=s[s.index("fn number(text:"):s.index("/// Whether CSS gives")]
    (root/'k_parse.rs').write_text(prefix+number+(here/'parse.inc').read_text())
    s=(root/'wire.rs').read_text()
    s=body(s,'pub(super) fn encode(', '    super::bridge::encode(entry,w)')
    (root/'k_wire.rs').write_text(s[:s.index("/// `rem`'s unit tag")]+(here/'wire.inc').read_text())
    p=root/'text.rs'
    s=body(p.read_text(),'fn value(v:', '''    let mut b=[0;384];
    let n=laser_style::ks_calc_literal(v.to_bits(),unit.name().as_bytes(),&mut b).unwrap();
    out.push_str(std::str::from_utf8(&b[..n as usize]).unwrap());''')
    s=body(s,'pub(super) fn math_function(', '    super::bridge::css(root,out)')
    s=body(s,'pub(super) fn env(', '    super::bridge::css(&Node::Env(term),out)')
    p.write_text(s[:s.index("/// A function's arguments")]+s[s.index('/// `env()` without'):s.index('/// A finite number')])
    p=root/'simplify.rs'
    p.write_text("use super::Node;\npub(super) fn simplify(root: Node) -> Node { super::bridge::simplify(&root) }\n")
    p=root/'substitute.rs'
    s=body(p.read_text(),'pub(super) fn value(','''    let (tag,p,x)=match d.resolve(env) {
        Dimension::Points(v)=>(0,0.0,v),
        Dimension::Percent(v)=>(1,v,0.0),
        Dimension::Calc(p,x)=>(2,p,x),
        Dimension::Compare(c)=>return c.wide(env,basis),
        _=>(3,0.0,0.0),
    };
    let mut bits=[0];
    laser_style::ks_calc_sub_value(tag,p.to_bits(),x.to_bits(),basis.is_some(),
        basis.unwrap_or_default().to_bits(),&mut bits).unwrap().then(||f64::from_bits(bits[0]))''')
    p.write_text((here/'substitute.inc').read_text()+s[s.index('pub(super) fn value('):])
