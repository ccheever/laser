lib.write_text(lib.read_text().replace('k::ct_turn(&mut state,found.is_some(),held,pressed,args.stride.into()).unwrap()','0u32'))
cargo('--test','game',refusal=True)
