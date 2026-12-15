from pathlib import Path
here=Path(__file__).parent

def observations(code):
    def splice(start,end,value):
        nonlocal code
        a=code.index(start)
        code=code[:a]+value+code[code.index(end,a):]
    splice('                let status = if value.holds','                (status, value.seen)', '                let status=verdict(value.holds as usize,1);\n')
    splice('            format!(\n                "cue','        });\n        let rows=', '''            text!(0,kind,cue.key.source.map_or_else(||text!(1),|e|text!(2,e)),cue.key.tick.0)
''')
    splice('        let status = if seen','    }\n\n    fn messages', '''        let rendered=joined(listed);
        let detail=if omitted==0{text!(3,seen,rendered)}else{text!(4,seen,omitted,rendered)};
        (verdict(seen,count),detail)
''')
    code=code.replace('format!("`{}` at {}", message.topic, message.tick.0)','text!(5,message.topic,message.tick.0)')
    splice('        let status = if seen','    }\n\n    fn look','''        (verdict(seen,count),text!(6,seen,joined(listed)))
''')
    splice('        let Some(index) = self.view_index','        let spec =', '''        let view=self.view_index(look.view);
        let camera=view.is_some_and(|i|self.views[i].camera().is_some());
        match scenario_k::sc_look_request(view.is_some(),camera,0).unwrap(){
            7=>return (Status::Refused,text!(7,look.view)),
            8=>return (Status::Failed,text!(8,look.view,self.sim.tick().0)),
            _=>{}
        }
        let index=view.unwrap();
''')
    splice('            let mut message = format!', '        assert!(outcome', '''            let n=report.seen.len();
            let code=scenario_k::sc_look_request(true,true,u32::try_from(n).expect("too many seen rows")).unwrap();
            return (Status::Failed,text!(code,n));
        }
''')
    splice('        let minimum = look.', '    }\n\n    fn budget', '''        let minimum=look.at_least_points.map_or_else(||text!(11),|m|text!(12,m[0],m[1]));
        (verdict(passed as usize,1),text!(13,look.target,look.view,view_width,view_height,look.inside_view,
            safe[0],safe[1],safe[2],safe[3],look.inside_safe_area,minimum,left,top,right,bottom,
            size[0],size[1],values[10]!=0,values[11]!=0))
''')
    splice('        if result==2 {','        let worst=', '''        if result==2 || result==3 {return (Status::Unverified,text!(12+result))}
''')
    code=code.replace('format!("maximum {value} at tick {}", worst.tick.0)','text!(16,value,worst.tick.0)')
    splice('        if pin.world.is_none()', '        let flags=', '')
    splice('        let moved_emitted=', '        let difference =', '''        let code=scenario_k::sc_pin_text(flags,moved).unwrap();
        if code!=19 {return (Status::Passed,text!(code,digest(world),digest(emitted)))}
''')
    splice('        (\n            Status::Failed,\n            format!(\n                "expected world', '    }\n}', '''        (Status::Failed,text!(19,pin.world.map_or_else(||text!(20),digest),
            pin.emitted.map_or_else(||text!(20),digest),digest(world),digest(emitted),
            difference.map_or(String::new(),|s|text!(21,s))))
''')
    return (here/'observe_text.rs').read_text()+code+'''
fn digest(value:u64)->String{
    let mut dst=[0;18];
    assert_eq!(scenario_k::sc_digest(value,&mut dst).unwrap(),18);
    String::from_utf8(dst.to_vec()).unwrap()
}
fn verdict(seen:usize,count:usize)->Status{
    [Status::Passed,Status::Failed][scenario_k::sc_observed(seen as u64,count as u64).unwrap() as usize]
}
'''
