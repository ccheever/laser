fn kind(q: &Question) -> u32 {
    match q {
        Question::Sample(_)=>0,
        Question::Baked{..}=>1,
        Question::Family(_)=>2,
        Question::Pages(_)=>3,
        Question::Close=>4,
        Question::Unmount(_)=>5,
        Question::Reuse{..}=>6,
        Question::Rejected{..}=>7,
        Question::Ask{..}=>8,
    }
}

fn loan(q: &Question) -> &Value {
    match q {
        Question::Sample(v) | Question::Baked{value:v,..} | Question::Unmount(v)=>v,
        _=>unreachable!(),
    }
}
