"""Install K forwards in a private workspace without changing any digest input."""
from pathlib import Path
here=Path(__file__).parent

def apply(dest):
    style=dest/'kernel/style/src'
    schema=dest/'kernel/schema'
    (style/'pt.rs').write_text((here/'bridge.inc').read_text().replace('exact_kernel_style::','crate::'))
    with (style/'lib.rs').open('a') as f:f.write('\nmod pt;\n')
    def forward(file,entries):
        p=(schema/'src' if file.startswith('schema/') else style)/(file.split('/')[-1]+'.rs')
        s=p.read_text()
        for owner,name,body in entries:
            start=s.index('impl '+owner+' {') if owner else 0
            at=s.index('fn '+name,start)
            indent='    ' if owner else ''
            j=s.index('{',at)+1
            end=s.index('\n'+indent+'}',j)
            s=s[:j]+'\n'+indent+'    '+body+s[end:]
        p.write_text(s)
    props=style/'props.rs'
    raw=props.read_text()
    props.write_text(raw[:raw.index('impl PropValue {')]+
                     (here/'values.inc').read_text()+raw[raw.index("/// One node's props"):])
    forward('props',[
        ('PropList','len(','laser_style::ks_pt_prefix(self.entries.len() as u32,false).unwrap() as u32 as usize'),
        ('PropList','is_empty(','laser_style::ks_pt_prefix(self.entries.len() as u32,false).unwrap()>>32!=0'),
        ('PropList','clear(','self.entries.truncate(laser_style::ks_pt_prefix(self.entries.len() as u32,true).unwrap() as u32 as usize)'),
        ('PropList','iter(','self.entries[..self.len()].iter().map(|(k,v)| (*k,v))'),
        ('PropList','set(','crate::pt::update(&mut self.entries,id,Some(value))'),
        ('PropList','remove(','crate::pt::update(&mut self.entries,id,None)'),
        ('PropList','position(','''let mut keys=[0;PropId::ALL.len()];
        for (key,(prop,_)) in keys.iter_mut().zip(&self.entries){*key=*prop as u32;}
        crate::pt::position(&keys[..self.entries.len()],id as u32)'''),
        ('PropList','link(','''self.str(PropId::Href).filter(|href|laser_style::ks_pt_link(href.as_bytes()).unwrap())'''),
        ('PropList','heading(','''let level=self.get(PropId::AccessibilityHeadingLevel).and_then(PropValue::as_int).unwrap_or(0);
        let n=laser_style::ks_pt_heading(crate::pt::field(self,PropId::AccessibilityRole),level).unwrap();
        (n!=0).then_some(n)''')
    ])
    forward('decorations',[
        ('Range','clamped(','crate::pt::bounds(laser_style::ks_pt_clamp(self.start,self.end,length).unwrap())'),
        ('Edit','between(','crate::pt::between(before,after)'),
        ('Edit','boundary(','laser_style::ks_pt_boundary(self.start,self.old_end,self.new_end,offset).unwrap()'),
        ('Decorations','resolve(','crate::pt::resolve(self,value)')
    ])
    forward('control',[
        ('','control_kind(','''use ControlKind::*;
    let kinds=[Checkbox,Switch,Radio,File,Select,Range,Date,Time,DateTimeLocal,Button,Progress,ProgressBar];
    let tag=laser_style::ks_control_control_kind(node_type as u32,crate::pt::field(props,PropId::Type),
        crate::pt::field(props,PropId::AccessibilityRole),props.get(PropId::Value).is_some(),props.get(PropId::Start).is_some()).unwrap();
    kinds.get(tag as usize).copied()'''),
        ('','default_control_size(','''let column=crate::style::metrics::column() as u32;
    let v=laser_style::ks_control_default_control_size(kind as u32,column,em).unwrap();
    (f32::from_bits(v as u32),f32::from_bits((v>>32) as u32))'''),
        ('','is_option_node(','laser_style::ks_control_is_option_node(node_type as u32,crate::pt::field(props,PropId::SemanticTag)).unwrap()'),
        ('','option_label(','crate::pt::label(text)'),
        ('Range','of(','crate::pt::range(props)'),
        ('Range','sanitize(','crate::pt::sanitize(self,value,None)'),
        ('Range','shown(','crate::pt::sanitize(self,0.,Some(crate::pt::field(props,PropId::Value)))'),
        ('Progress','of(','crate::pt::progress(props)'),
        ('Progress','fraction(','laser_style::ks_pt_fraction(self.value,self.max).unwrap()'),
        ('','text_maxlength(','crate::pt::maxlength(props)'),
        ('','limit_text<','crate::pt::limit(props,text)')
    ])
    mono=style/'mono_text.rs'
    original=mono.read_text()
    mono.write_text(original[:original.index('#[derive(Clone, Copy)]')]+
                    original[original.index('/// Deterministic monospace'):original.index('impl Default for Monospace')]+
                    (here/'fields.inc').read_text().replace('exact_kernel_style::','crate::')+
                    (here/'projection.inc').read_text())
    forward('schema/enums',[
        (name,'from_css(',f'Self::ALL.get(laser_style::ks_pt_enum({i},text.as_bytes()).unwrap() as usize).copied()')
        for i,name in enumerate(('TextDecorationLine','ScrollSnapType','ScrollSnapAlign'))]+[
        ('ScrollSnapType','axes(','''let flags=laser_style::ks_pt_flags(1,self as u32).unwrap();
        (flags&1!=0,flags&2!=0)'''),
        ('ScrollSnapType','mandatory(','laser_style::ks_pt_flags(1,self as u32).unwrap()&4!=0'),
        ('ScrollSnapAlign','along(','''let v=laser_style::ks_pt_flags(2,self as u32).unwrap();
        let i=(if vertical{v}else{v>>8})&255;
        [SnapAlign::Start,SnapAlign::Center,SnapAlign::End].get(i as usize).copied()'''),
        ('TouchAction','pinch_zoom(','laser_style::ks_pt_flags(3,self as u32).unwrap()&256!=0'),
        ('TouchAction','pans(','Self::ALL[(laser_style::ks_pt_flags(3,self as u32).unwrap()&255) as usize]')
    ])
    # build.rs is itself hashed. Leave the file read by the digest intact.
    manifest=schema/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('build = "build.rs"','build = "pt_build.rs"'))
    old=(schema/'build.rs').read_text()
    anchor='let code = generate(&schema, digest);'
    assert old.count(anchor)==1
    (schema/'pt_build.rs').write_text(old.replace(anchor,anchor+'''
    let start=code.find("impl TouchAction {").unwrap();
    let body="packed_find(Self::NAMES, Self::ENDS, name).map(|i| Self::ALL[i])";
    let i=start+code[start..].find(body).unwrap();
    let mut code=code;
    code.replace_range(i..i+body.len(),"Self::ALL.get(laser_style::ks_pt_enum(3,name.as_bytes()).unwrap() as usize).copied()");
    for (i, family) in ["TextDecorationLine","ScrollSnapType","ScrollSnapAlign","TouchAction"].iter().enumerate(){
        let at=code.find(&format!("impl {family} {{")).unwrap();
        let name="packed_name(Self::NAMES, Self::ENDS, self as usize)";
        let start=at+code[at..].find(name).unwrap();
        let view=format!("let span=laser_style::ks_pt_name({i},self as u32).unwrap(); &Self::NAMES[span as u32 as usize..(span>>32) as usize]");
        code.replace_range(start..start+name.len(),&view);
    }
    '''))
    for axes in [True,False]:
        owner='FontVariations' if axes else 'FontFeatures'
        field='axes' if axes else 'features'
        unit='schema/font_variations' if axes else 'schema/font_features'
        value='f32::from_bits(words[2*i+1])' if axes else 'words[2*i+1]'
        num='n.to_bits()' if axes else 'n'
        decode='f32::from_bits(v as u32)' if axes else 'v as u32'
        tag=str(axes).lower()
        pack=f'let data=self.{field}().iter().flat_map(|&(t,n)|[t,{num}]).collect::<Vec<_>>();\n        '
        load=f'''let mut result=Self::DEFAULT;
        result.len=n as u8;
        for i in 0..n as usize{{result.{field}[i]=(words[2*i],{value});}}
        '''
        read=f'''let mut words=[0;32];
        let n=laser_style::ks_pt_font(css.as_bytes(),{tag},&mut words).unwrap();
        '''
        view=f'laser_style::ks_pt_font_view({tag},self.len as u32).unwrap()'
        entries=[
            (owner,field+'(',f'&self.{field}[..{view} as u32 as usize]'),
            (owner,'is_empty(',view+'>>32!=0'),
            (owner,'css(',pack+'''let mut dst=alloc::vec![0;128];
        loop{
            let n=laser_style::ks_pt_font_text(&data,'''+tag+''',&mut dst).unwrap();
            if n==u32::MAX-1{dst.resize(2*dst.len(),0);continue}
            assert!(n as usize<=dst.len());dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap();
        }'''),
            (owner,'get(',pack+'''let v=laser_style::ks_pt_lookup(&data,u32::from_be_bytes(*tag)).unwrap();
        (v!=u64::MAX).then_some('''+decode+')')
        ]
        if axes:
            entries+=[
                (owner,'parse(',read+'if n>Self::MAX as u32{return None}\n        '+load+'Some(result)'),
                (owner,'from_axes(','''let data=axes.iter().flat_map(|&(t,v)|[t,v.to_bits()]).collect::<Vec<_>>();
        let mut words=[0;16];let n=laser_style::ks_pt_axes(&data,&mut words).unwrap();
        '''+load+'result')
            ]
        else:
            entries.append((owner,'check(',read+'''if n>Self::MAX as u32{let mut error=[0u8;128];
            let size=laser_style::ks_pt_font_error(n,&mut error).unwrap();
            let message=match n{
            17=>SHAPE,
            18=>"a feature's tag is exactly four printable ASCII characters, as `\\\"tnum\\\"`",
            19=>"a feature's tag is a string on one line",
            20=>"a feature's value is a non-negative integer, `on` or `off`",
            21=>"at most 16 distinct features in one font-feature-settings",
            _=>unreachable!()
            };
            assert_eq!(message.as_bytes(),&error[..size as usize]);
            return Err(message)
        }
        '''+load+'Ok(result)'))
        forward(unit,entries)
        path=schema/'src'/(unit.split('/')[-1]+'.rs')
        payload='f32::from_bits((v>>32) as u32)' if axes else '(v>>32) as u32'
        with path.open('a') as f:
            f.write(f"""
impl {owner} {{
    #[doc(hidden)]
    pub fn pt_rows(words: &[u64]) -> Self {{
        let mut result=Self::DEFAULT;
        result.len=words.len() as u8;
        for (i,&v) in words.iter().enumerate() {{
            result.{field}[i]=(v as u32,{payload});
        }}
        result
    }}
}}
""")
