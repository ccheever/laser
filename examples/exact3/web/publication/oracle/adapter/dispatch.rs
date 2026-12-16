// The Rust frame owns the two paths and any borrowed recording. K selects
// which recording, cold policy, transport and measurement reach build_for.
fn publication_options(options: &Build) -> publication::WebBuild {
    publication::WebBuild {
        app: 1, destination: 2, development: options.development.into(),
        fragment: options.fragment.is_some().into(),
    }
}

fn publication_dispatch(options: &Build, recording: Option<&build_record::Recording<'_>>,
                        job: publication::WebPublication) -> Envelope {
    assert!(job.phase == 1);
    build_for(options, [None, recording][job.recording as usize],
        [ColdEntries::Automatic, ColdEntries::Full, ColdEntries::CompareDeferred][job.cold as usize],
        [drawing::Transport::Worker, drawing::Transport::PageTrial][job.transport as usize],
        [Measure::ExactBrotli, Measure::RawOnly][job.measure as usize], &mut Default::default())
}

pub fn build_unmeasured(options: &Build) -> Envelope {
    publication_dispatch(options, None,
        publication::web_build_unmeasured(publication_options(options)).unwrap())
}

pub fn build_recorded_with_measure(options: &Build, recording: Option<&build_record::Recording<'_>>,
                                   measure: Measure) -> Envelope {
    publication_dispatch(options, recording, publication::web_build_recorded_with_measure(
        publication_options(options), recording.is_some().into(), measure as u32).unwrap())
}

pub fn build_with_cold_entries(options: &Build, cold_entries: ColdEntries) -> Envelope {
    publication_dispatch(options, None, publication::web_build_with_cold_entries(
        publication_options(options), cold_entries as u32).unwrap())
}

pub fn build_recorded(options: &Build, recording: Option<&build_record::Recording<'_>>) -> Envelope {
    publication_dispatch(options, recording, publication::web_build_recorded(
        publication_options(options), recording.is_some().into()).unwrap())
}

pub fn build_with_page_drawer_for_lab(options: &Build) -> Envelope {
    publication_dispatch(options, None,
        publication::web_build_with_page_drawer_for_lab(publication_options(options)).unwrap())
}
