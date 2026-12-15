fn ibx_agent(seed:u64, turn:bool)->[u32;33]{
    let mut state=[0;33];
    assert!(crate::k::ibx_seed(seed,turn,&mut state).unwrap());
    state
}
