from pathlib import Path
here=Path(__file__).parent

def presentation(src,body):
    p=src/'run/types.rs'
    code=p.read_text().replace('    check: fn(&Read', '    pub(super) check: fn(&Read')
    code=body(code,'pub(super) fn evaluate(',(here/'condition.rs').read_text())
    code=body(code,'pub fn entity(entity:', '        Self{target:LookTarget::Entity(entity),view,inside_view:false,inside_safe_area:false,at_least_points:None}.configure(0,[0.0;2])')
    code=body(code,'pub fn inside_view(', '        self.configure(1,[0.0;2])')
    code=body(code,'pub fn inside_safe_area(', '        self.configure(2,[0.0;2])')
    code=body(code,'pub fn at_least(', '        self.configure(3,[width,height])')
    code+="""
impl Look {
    fn configure(mut self,op:u32,xy:[f32;2])->Self{
        let [x,y]=self.at_least_points.unwrap_or_default();
        let mut spec=[self.inside_view as u32+2*self.inside_safe_area as u32+4*self.at_least_points.is_some() as u32,x.to_bits(),y.to_bits()];
        assert!(scenario_k::sc_look_edit(&mut spec,op,xy[0].to_bits(),xy[1].to_bits()).unwrap());
        self.inside_view=spec[0]&1!=0;
        self.inside_safe_area=spec[0]&2!=0;
        self.at_least_points=(spec[0]&4!=0).then(||[spec[1],spec[2]].map(f32::from_bits));
        self
    }
}
"""
    code=body(code,'impl fmt::Display for LookTarget {\n    fn fmt',(here/'target.rs').read_text())
    code=body(code,'pub(super) fn matches(', """
        let (tag,a,b)=match self{
            Self::Entity(e)=>(0,e.index,e.generation),Self::Instance{scope,..}=>(1,scope.0,scope.1)
        };
        let (entity,index,generation)=match &seen.owner{
            Owner::Entity(e)=>(true,e.index,e.generation),_=>(false,0,0)
        };
        scenario_k::sc_target_matches(tag,a,b,entity,index,generation).unwrap()""")
    code=body(code,'pub(super) fn action(', """
        if !scenario_k::sc_action(step_tag(self)).unwrap(){return None}
        match self {
            Self::Press{player,action}|Self::Release{player,action}|Self::Hold{player,action,..}=>Some((*player,action)),
            _=>unreachable!()
        }""")
    for _ in range(2):
        start=code.index('    fn text(&self)')
        code=code[:start]+code[code.index('\n}',start):]
    code=body(code,'pub(super) fn text(&self)',"""
        let (tag,a,b,key,detail,scope)=parts(self);
        let emit=|dst:&mut [u8]|scenario_k::sc_caption(tag,a,b,key.as_bytes(),detail.as_bytes(),scope.as_bytes(),dst).unwrap();
        let n=emit(&mut []);
        assert_ne!(n,u32::MAX);
        let mut buf=vec![0;n as usize];
        assert_eq!(emit(&mut buf),n);
        String::from_utf8(buf).unwrap()""")
    code+='\nuse super::step_tag;\n'+(here/'parts.rs').read_text()
    code+="""
fn pair([x,y]:[f32;2])->String {
    let mut buf=[0;128];
    let n=scenario_k::sc_pair(x.to_bits(),y.to_bits(),&mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
"""
    p.write_text(code)
    p=src/'run/observe.rs'
    code=p.read_text()
    start=code.index('        let seen = all')
    code=code[:start]+'''        let rows=observed_rows(all.iter().map(|(s,c)|(s.as_str(),c.key.source)));
        let seen=scenario_k::sc_matches(&rows,name.as_bytes(),source.is_some(),
            source.map_or(0,|e|e.index),source.map_or(0,|e|e.generation)).unwrap() as usize;
'''+code[code.index('        let status = if seen',start):]
    code=code.replace('let seen = all.iter().filter(|message| message.topic == topic).count();','''let rows=observed_rows(all.iter().map(|m|(m.topic.as_str(),None)));
        let seen=scenario_k::sc_matches(&rows,topic.as_bytes(),false,0,0).unwrap() as usize;''')
    from adapter.observe import observations
    p.write_text(observations(code)+(here/'journal.rs').read_text())
