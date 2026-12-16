lib.write_text(lib.read_text().replace('k::ct_tick(&mut row,keys,args.stride.into()).unwrap()','0u32'))
cargo('--test','game',refusal=True)
