fn input_gate(input:&[u8],tick:u64,version:u32,capsule:bool) -> Result<(),LoadError> {
    let code=crate::ks::gc_saves_input(input,tick,version,capsule,crate::development::DELIVERY,
        cfg!(exact_game_two_contacts),&mut vec![0;input.len()+8]).unwrap();
    let what=match code {
        0=> return Ok(()),
        760=>return Err(LoadError::Content(crate::development::delivery())),
        761=>return Err(LoadError::Content(crate::development::recording())),
        11=>"pending ticks in ascending order, none before the saved tick; queue through Sim::input",
        12=>"at most 256 buffered or queued actions per player; consume or reduce pending presses",
        13=>"held pointer moves for an unrun tick; queue other input through Sim::input",
        14=>"press anchor for a contact that is not held; queue pointer input through Sim::input",
        15=>"duplicate press anchor for one contact; queue pointer input through Sim::input",
        _=>panic!("wire error {code} on typed input"),
    };
    Err(DecodeError::Invalid{at:0,what}.into())
}
