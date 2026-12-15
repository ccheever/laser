impl<T: LayoutTree> LayoutJob<T> {
    pub(crate) fn obs_flags(&self) -> u32 {
        FLAGS
        flags
    }
    pub(crate) fn unfinished(&self) -> Option<&'static str> {
        REASONS[observe_k::la_layout_job_unfinished(self.obs_flags()).unwrap() as usize]
    }
}
const REASONS:[Option<&str>;8]=[None,Some("commit"),Some("rollback"),Some("removal"),Some("revalidation"),Some("turn"),Some("layout"),Some("batch of writes")];
pub(crate) fn obs_allowed(name:&str)->u32 {
    1<<REASONS.iter().position(|&s| s==Some(name)).unwrap()
}
macro_rules! finished {
    ($job:expr, $call:literal $(, $with:literal)*) => {
        debug_assert!(
            observe_k::la_finished($job.obs_flags(),0 $(| $crate::incremental::obs_allowed($with))*).unwrap(),
            concat!("`", $call, "` before the {} is finished"),$job.unfinished().unwrap_or_default()
        )
    };
}
pub(crate) use finished;
macro_rules! in_turn {
    ($job:expr, $call:literal) => {
        finished!($job, $call, "turn");
        debug_assert!(observe_k::la_in_turn($job.obs_flags()).unwrap(),concat!("`", $call, "` with no turn open"));
    };
}
pub(crate) use in_turn;
