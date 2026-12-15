    let mut state=vec![0u32;32];
    let mut edges=vec![0u32;32];
    let mut row=lb_trim_input(tree,container,[0;3]);
    loop {
        match lb_native::lb_block_margin_trim_resolve(self as u32,&row,&mut state,&mut edges).unwrap() {
            0=>return Ok(edges[..3*state[9] as usize].chunks_exact(3)
                .map(|e|(NodeKey{index:e[0],generation:e[1]},e[2] as usize)).collect()),
            1=>{
                let parent=NodeKey{index:state[6],generation:state[7]};
                let child=tree.children(parent)[state[8] as usize];
                row=lb_trim_input(tree,child,[state[6],state[7],state[8]]);
            },
            2=>return Err("margin-trim block container"),
            3=>return Err("margin-trim block flow"),
            4=>return Err("margin-trim requires layout"),
            5=>return Err("margin-trim invalid length"),
            n if n>=16=>{
                state.resize(n as usize,0);
                edges.resize(n as usize,0);
            },
            n=>panic!("invalid trim protocol {n}"),
        }
    }
