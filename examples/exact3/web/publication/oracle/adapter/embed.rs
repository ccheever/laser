use crate::{build_for, build_record, census, diagnostic::usage, drawing, plan::Plan,
    projection::Page, route_embed::EmbedBuild, Build, ColdEntries};
use exact_op::Envelope;

pub(crate) fn render(mut f: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut buf = vec![0u8; 8192];
    loop {
        let n=f(&mut buf);
        if n!=-1 {
            buf.truncate(usize::try_from(n).expect("invalid publication input"));
            return String::from_utf8(buf).unwrap();
        }
        let cap=buf.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(cap>buf.len());
        buf.resize(cap,0);
    }
}

// Marshal the projection's strings in field order. K owns the output
// field index, launch split, viewport prefix and renderer selection.
pub(crate) fn page_bytes(plan: &Plan, page: &Page, title: &str, lang: &str, ink: &str,
    css: &str, viewport_meta: &str, viewport: &str, editable: bool,
    root: Option<&str>, scheme: Option<&str>, modes: &str, layout: &str,
    embed: Option<&EmbedBuild>, app_id: Option<&str>) -> String {
    let mut data = Vec::new();
    let mut offsets = vec![0];
    for field in [title, page.head.title.as_deref().unwrap_or_default(), lang,
        page.head.description.as_deref().unwrap_or_default(), ink, css, viewport_meta,
        &page.request_head.preconnect, &page.host_head, &page.root_mode, viewport,
        &page.html, &page.request_head.html].into_iter().chain(page.hero_preloads.iter().map(|s|s.as_str())) {
        data.extend_from_slice(field.as_bytes());
        offsets.push(u32::try_from(data.len()).unwrap());
    }
    let mut names = Vec::new();
    let mut routes = Vec::new();
    if embed.is_some() {
        names.extend_from_slice(app_id.unwrap_or_default().as_bytes());
        routes.extend([plan.routes.len().try_into().unwrap(), 0, names.len().try_into().unwrap()]);
        for r in &plan.routes {
            for s in [plan.str(r.name), plan.str(r.pattern)] {
                routes.extend([u32::try_from(names.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
                names.extend_from_slice(s.as_bytes());
            }
            routes.push(r.parent.map_or(u32::MAX, |p|p.0));
        }
    }
    let tag=embed.and_then(|e|e.custom_element.as_deref()).unwrap_or_default().as_bytes();
    let mut fields=vec![0; offsets.len()];
    render(|dst| publication::web_publication_page(&data, &offsets,
        page.head.title.is_some(), page.head.description.is_some(), editable,
        page.shape_data.as_bytes(), page.activation.as_bytes(), root.is_some(),
        root.unwrap_or_default().as_bytes(), scheme.unwrap_or_default().as_bytes(),
        scheme.is_some(), modes.as_bytes(), layout.as_bytes(), embed.is_some(),
        &routes, &names, tag, embed.map_or(0, |e|e.history as u32),
        plan.router.is_some(), page.press_haptic, &mut fields, dst).unwrap())
}

pub fn build_embed(options: &Build, embed: &EmbedBuild) -> Envelope {
    build_recorded_embed(options, embed, None)
}

pub fn build_recorded_embed(options: &Build, embed: &EmbedBuild,
    recording: Option<&build_record::Recording<'_>>) -> Envelope {
    let tag=embed.custom_element.as_deref().unwrap_or_default().as_bytes();
    let present=embed.custom_element.is_some();
    let fragment=options.fragment.is_some();
    let build=publication::WebBuild { app:1, destination:1, development:options.development.into(),
        fragment:fragment.into() };
    let desc=publication::WebEmbedBuild { history:embed.history as u32, custom_element:present.into() };
    let mut initial=publication::WebCensus::default();
    let job=publication::web_publication_embed_start(build,desc,1,recording.is_some().into(),
        tag,&mut initial).unwrap();
    if job.phase==4 {
        return usage(render(|dst| publication::web_publication_embed_usage(
            fragment,present,tag,dst).unwrap()));
    }
    let mut census=census::Census::default();
    assert_eq!(job.phase,1);
    census.embed=[None,Some(embed)][initial.embed as usize].cloned();
    let recording=[None,recording][job.recording as usize];
    let cold=[ColdEntries::Automatic,ColdEntries::Full,ColdEntries::CompareDeferred];
    let transports=[drawing::Transport::Worker,drawing::Transport::PageTrial];
    let measures=[crate::Measure::ExactBrotli,crate::Measure::RawOnly];
    build_for(options,recording,cold[job.cold as usize],
        transports[job.transport as usize],measures[job.measure as usize],&mut census)
}
