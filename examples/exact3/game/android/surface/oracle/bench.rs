fn pair(i: u32,k: bool)->u64 {
    let index=i%3;
    let tag=if k {ffi::gas_game(index).unwrap().factory}
        else {[1,2].get(index as usize).copied().unwrap_or(0)};
    tag.into()
}
