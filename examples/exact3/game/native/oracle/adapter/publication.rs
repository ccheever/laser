fn json_f32(v:f32)->String {
    let mut bytes=[0;64];
    let n=gn::gn_report_float(v.to_bits(),&mut bytes).unwrap();
    String::from_utf8(bytes[..usize::try_from(n).unwrap()].to_vec()).unwrap()
}

fn format_owner(owner:&Owner)->String {
    let (instance,a,b,key):(bool,u32,u32,&[u8])=match owner{
        Owner::Entity(e)=>(false,e.index,e.generation,&[]),
        Owner::Instance{scope,key}=>(true,scope.0,scope.1,key),
    };
    let n=gn::gn_owner(instance,a,b,key,&mut []).unwrap();
    let mut buf=vec![0;usize::try_from(n).unwrap()];
    assert_eq!(gn::gn_owner(instance,a,b,key,&mut buf).unwrap(),n);
    String::from_utf8(buf).unwrap()
}

fn write_capture(drawn:&Drawn,screenshot:Option<&Path>,report:Option<&Path>,flipped:bool)->Result<(),String>{
    publish(drawn,screenshot,report,flipped,None).map(|_|())
}

fn write_with(command:&Command,world:&mut World,drawn:&Drawn,writer:&mut crate::durable::Writer)->Result<String,String>{
    publish(drawn,command.screenshot.as_deref(),command.report.as_deref(),world.is(Seed::ScreenshotFlipped),
            Some((command,world,writer)))
}

fn publish(drawn:&Drawn,screenshot:Option<&Path>,report:Option<&Path>,flipped:bool,
    mut full:Option<(&Command,&mut World,&mut crate::durable::Writer)>)->Result<String,String>{
    let mut flags=u32::from(screenshot.is_some())
        | (u32::from(drawn.picture.is_some())<<1)
        | (u32::from(report.is_some())<<2)
        | (u32::from(drawn.sound.is_some())<<7)
        | (u32::from(flipped)<<8)
        | (u32::from(full.is_none())<<9);
    if let Some((cmd,world,_))=&full{
        flags|=(u32::from(cmd.frames.is_some())<<3)
            | (u32::from(world.frames.is_some())<<4)
            | (u32::from(cmd.save.is_some())<<5)
            | (u32::from(cmd.hash)<<6);
    }
    let mut saved=Vec::new();
    let mut step=0;
    let mut failure=None;
    loop {
        step=gn::gn_publish(step,failure.is_none(),flags).unwrap();
        let result:Result<(),String>=match step{
            1|11=>write_file(screenshot.unwrap(),&png(drawn.picture.as_ref().unwrap(),drawn.report.pixels,step==11)),
            2=>write_file(report.unwrap(),json(drawn).as_bytes()),
            3=>{
                let (cmd,world,_)=full.as_ref().unwrap();
                write_file(cmd.frames.as_deref().unwrap(),world.frames.as_deref().unwrap())
            }
            4=>full.as_mut().unwrap().1.session.save().map(|v|saved=v).map_err(Into::into),
            5=>{
                let (cmd,_,writer)=full.as_mut().unwrap();
                let path=cmd.save.as_deref().unwrap();
                writer.replace(path,&saved,|_|{}).map_err(|e|format!("{}: {e}; fix: name a writable path",path.display()))
            }
            6=>full.as_mut().unwrap().1.persist(),
            7=>return Ok(String::new()),
            8=>return Ok(format!("{:016x}\n",drawn.hash)),
            9=>return Ok(format!("{:016x}\n{}\n",drawn.hash,drawn.sound.as_ref().unwrap())),
            10=>return Err(failure.unwrap()),
            _=>unreachable!()
        };
        failure=result.err();
    }
}
