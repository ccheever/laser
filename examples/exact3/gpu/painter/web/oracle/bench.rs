fn pair(i:u32,k:bool)->u64{
    let turns=i%11;
    let submissions=i%5;
    let pending=i%3;
    let trim_turns=(i/2)%4;
    let trim_submissions=(i/3)%3;
    let ok=if k {ffi::gpw_law(&ffi::GpwDriven{turns,submissions,pending,trim_turns,trim_submissions}).unwrap()}
        else {(submissions+1..=submissions+3).contains(&turns)&&pending>=1&&(trim_turns,trim_submissions)==(2,1)};
    ok.into()
}
