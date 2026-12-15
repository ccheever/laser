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

pub(crate) fn fragment_document(root: &str, scheme: Option<&str>, mode_css: &str,
    layout_css: &str, page_html: &str) -> String {
    render(|dst| publication::web_fragment_document(root.as_bytes(),
        scheme.unwrap_or_default().as_bytes(),scheme.is_some(),mode_css.as_bytes(),
        layout_css.as_bytes(),page_html.as_bytes(),dst).unwrap())
}

pub(crate) fn bundle_module(plan: &Plan, page: &Page, root_css: &str, embed: &EmbedBuild,
    app_id: Option<&str>) -> String {
    let mut names=app_id.unwrap_or_default().as_bytes().to_vec();
    let mut routes=vec![plan.routes.len().try_into().unwrap(),0,names.len().try_into().unwrap()];
    for r in &plan.routes {
        for s in [plan.str(r.name),plan.str(r.pattern)] {
            routes.extend([u32::try_from(names.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
            names.extend_from_slice(s.as_bytes());
        }
        routes.push(r.parent.map_or(u32::MAX,|p|p.0));
    }
    render(|dst| publication::web_publication_module(&routes,&names,page.html.as_bytes(),page.shape_data.as_bytes(),
        page.activation.as_bytes(),root_css.as_bytes(),
        embed.custom_element.as_deref().unwrap_or_default().as_bytes(),
        embed.history as u32,plan.router.is_some(),page.press_haptic,dst).unwrap())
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
