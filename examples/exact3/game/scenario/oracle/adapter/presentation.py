from pathlib import Path
here=Path(__file__).parent

def presentation(src,body):
    p=src/'run/types.rs'
    code=p.read_text()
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
    p.write_text(code+(here/'journal.rs').read_text())
