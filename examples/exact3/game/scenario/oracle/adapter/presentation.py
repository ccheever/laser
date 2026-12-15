from pathlib import Path
here=Path(__file__).parent

def presentation(src,body):
    p=src/'run/types.rs'
    code=p.read_text()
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
