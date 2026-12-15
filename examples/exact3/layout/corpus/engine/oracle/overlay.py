from pathlib import Path

folder=Path('engine/oracle')
def read(name):
    return (folder/(name+'.rs')).read_text()

def replace(s,func,body):
    i=s.index('{',s.index('fn '+func+'('))
    j=s.index('\n}',i)
    return s[:i+1]+'\n'+body+s[j:]

def overlay(s):
    for name,insert in [('project',read('pack')+read('project')),('solve',read('solve'))]:
        i=s.index('fn '+name+'(')
        s=s[:i]+insert+s[s.index('\n}',i)+2:]
    s=replace(s,'face_metrics','''    let mut raw=[0;7];
    assert!(crate::lc::lc_engine_face_metrics(em.to_bits(),&mut raw).unwrap());
    let [ascent,descent,line_gap,x_height,alphabetic_baseline,ideographic_baseline,hanging_baseline]=raw.map(f32::from_bits);
    FontMetrics{ascent,descent,line_gap,x_height,alphabetic_baseline,ideographic_baseline,hanging_baseline}''')
    s=replace(s,'browser_pixels','    crate::lc::lc_engine_browser_pixels(units).unwrap()')
    s=replace(s,'overflow_directions','''    let r=crate::lc::lc_engine_overflow_directions(style.writing.direction==Direction::Rtl,
        style.overflow[0] as u32,style.overflow[1] as u32,style.display as u32,style.flex_direction as u32,style.flex_wrap as u32).unwrap();
    (r&1!=0,r&2!=0)''')
    s=replace(s,'line_extent','''    let mut rect=[0;4];
    let rows=lines.iter().flat_map(|l|[l.inline_extent[0].raw(),l.origin.y.raw(),l.inline_extent[1].raw(),l.height.raw()]).collect::<Vec<_>>();
    (crate::lc::lc_engine_line_extent(&rows,&mut rect).unwrap()==1).then_some(rect)''')
    return replace(s,'axis_extent','''    let (a,b)=content.unwrap_or_default();
    crate::lc::lc_engine_axis_extent(reversed,size,start_border,end_border,overflow_start,overflow_end,content.is_some(),a,b).unwrap()''')

def lines(s):
    i=s.index('{',s.index('fn holds('))
    j=s.index('\n    }',i)
    s=s[:i+1]+'''
        let g=glyphs.iter().flat_map(|&(id,p)|[id as u64,p as u64]).collect::<Vec<_>>();
        crate::lc::lc_lines_holds(self.text.as_bytes(),base as u64,&g).unwrap()'''+s[j:]
    i=s.index('            let out_of_flow')
    j=s.index('\n        }\n    }',i)
    return s[:i]+'''            let rendered=style.display==Display::Contents && !inside_inline && rendered_text(tree,child);
            let measured=style.display==Display::Inline && tree.has_measured_leaf(child);
            match crate::lc::lc_lines_member(style.display as u32,style.float as u32,style.position as u32,
                inside_inline,!paragraph.text.is_empty(),rendered,measured).unwrap(){
                0=>(),
                1=>members(tree,paragraph,done,child,inside_inline),
                2=>{text(tree,paragraph,child); members(tree,paragraph,done,child,inside_inline);},
                3=>{text(tree,paragraph,child); members(tree,paragraph,done,child,true);},
                4=>paragraph.text.push(char::from(1)),
                5=>done.push(std::mem::take(paragraph)),
                _=>unreachable!(),
            }'''+s[j:]

def legacy(s):
    s=s[:s.index('impl Paragraph {')]+read('ranges')+read('legacy_adapter')+s[s.index('#[cfg(test)]'):]
    return replace(s,'candidates','''    let mut dst=vec![0;3*text.len()];
    let n=crate::lc::lc_lines_legacy_candidates(text.as_bytes(),at as u64,mode as u32,&mut dst).unwrap();
    dst[..usize::try_from(n).unwrap()*3].chunks_exact(3).map(|v|(v[0] as usize..v[1] as usize,char::from_u32(v[2] as u32).unwrap())).collect()''')

def install(src,original):
    for name,f in [('engine.rs',overlay),('lines.rs',lines),('lines_legacy.rs',legacy)]:
        (src/name).write_text(f((original/name).read_text()))

def native_check():
    from group import compile_oracle,run,json
    from source import engine_tests
    def change(s):
        start=s.index('pub(crate) fn face_metrics(')
        original=s[start:s.index('\n}',start)+2].replace('fn face_metrics(', 'fn lc_expected_metrics(')
        s=overlay(s)+'\n'+original+'\n'
        s=s.replace('let (e, m, t) = lc_pack','let (e,m,t)=lc_pack')
        target='let (e,m,t)=lc_pack'
        assert target in s
        step='crate::lc::lc_engine_solve(&mut state, event, value).unwrap()'
        assert step in s
        s=s.replace(step,'if std::env::args().nth(1).as_deref()==Some("skip-solve"){5}else{'+step+'}')
        return s.replace(target,'if std::env::args().nth(1).as_deref()==Some("skip") {return Ok(Reading::Frames(Vec::new()));} '+target)+'''
pub fn lc_replay()->usize{tests::lc_all()}
'''
    main='''mod lc {include!(concat!(env!("LC_LIB"),"/engine.rs"));}
fn main(){
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(move|p|{if p.payload_as_str()!=Some("seeded solver panic"){hook(p);}}));
    let tested=engine::lc_replay();
    let mut sizes=0;
    for x in 0..=65535u16 {
        sizes+=1;
        let em=f32::from(x)/64.;
        let m=engine::lc_expected_metrics(em);
        let k=engine::face_metrics(em);
        assert_eq!([m.ascent,m.descent,m.line_gap,m.x_height,m.alphabetic_baseline,m.ideographic_baseline,m.hanging_baseline].map(f32::to_bits),[k.ascent,k.descent,k.line_gap,k.x_height,k.alphabetic_baseline,k.ideographic_baseline,k.hanging_baseline].map(f32::to_bits),"{em}");
    }
    println!("{}",serde_json::json!([tested,sizes,lines::lc_grammar()]));
}'''
    exe=compile_oracle('engine_native',main,{'engine.rs':change,'engine_tests.rs':engine_tests,
        'lines.rs':read('grammar')},['engine'])
    tests,sizes,counts=json.loads(run(exe))
    assert sum(counts[:2])==sum(counts[2:])>=1_000_000 and min(counts)>0
    failure=run(exe,'skip',failure=True)
    assert b'names box 9' in failure or b'unwrap_err' in failure,failure[:500]
    assert b'budget of' in run(exe,'skip-solve',failure=True)
    return {'engine_cases':tests,'metric_sizes':sizes,'job_bypass_refused':True,'candidates_valid_invalid':counts[:2],'holds_false_true':counts[2:],'project_bypass_refused':True}
