pub(crate) fn step_tag(step:&Step)->u32{
    #[allow(unreachable_patterns)]
    match step {
        Step::Press{..}=>0,Step::Release{..}=>1,Step::Hold{..}=>2,Step::Pointer{..}=>3,
        Step::Message{..}=>4,Step::Axis{..}=>5,Step::Advance(_)=>6,Step::Wait{..}=>7,
        Step::CheckpointRestore{..}=>8,Step::Rollback{..}=>9,Step::SaveLoad=>10,Step::RecordReplay=>11,_=>unreachable!()
    }
}
