pub(super) fn ce_tag(event:&Event)->u32 {
    match event{
        #[cfg(exact_native)]
        Event::Native{..}=>0,
        Event::Press{..}=>1, Event::Text{..}=>2, Event::Back=>3,
        Event::DismissModal{..}=>4, Event::Scroll{..}=>5, Event::Clock{..}=>6,
        Event::Observed{..}=>7, Event::Shown{..}=>8,
        #[cfg(exact_native)]
        Event::Submit{..}=>9,
    }
}
