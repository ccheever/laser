pub(super) fn presentation_refusals(plan:&Plan)->(Vec<MacosAdmissionRefusal>,bool) {
    let mut sites:[BTreeSet<AdmissionSite>;3]=[
        exact_core_link::refresh_sites(plan).collect(),
        exact_core_link::press_feedback_bindings(plan).map(AdmissionSite::Binding).collect(),
        exact_core_link::animation_bindings(plan)
            .filter(|id| !opacity_keyframes(plan, &plan.binding(*id)))
            .map(AdmissionSite::Binding).collect(),
    ];
    let order=crate::adapter::presentation(sites[0].len(),sites[1].len(),sites[2].len());
    let mut refusals=Vec::new();
    let mut motion=false;
    for tag in order {
        let text=crate::adapter::render(|dst| crate::adapter::k::mac_refusal(tag.into(),dst));
        let mut fields=text.split(char::from(0));
        let flag=fields.next().unwrap();
        motion |= flag=="1";
        refusals.push(MacosAdmissionRefusal {
            sites:std::mem::take(&mut sites[usize::from(tag)-1]),
            key:Some(fields.next().unwrap().to_owned()),
            message:fields.next().unwrap().to_owned(),
            guidance:Some(fields.next().unwrap().to_owned())
        });
    }
    (refusals,motion)
}
