"""Connect publication and projection in the disposable engine."""
from adapter.install import part, publish
from adapter.loans import publish_loans
from projection.oracle.adapter.install import images, publication, structure, read
from projection.oracle.adapter.loans import epoch, visits

def project(engine,src,stock):
    for name in ['publication.rs','publication/structure.rs','image_sizes.rs','native.rs','routing.rs']:
        (src/name).write_bytes((stock/name).read_bytes())
    # Use the provider's VisitRows, inspector and iterator. Publication
    # supplies both the visit prefix and the URL spans for those rows.
    visits(src)
    path=src/'routing.rs'
    text=path.read_text()
    routing=(stock/'routing.rs').read_text()
    presentation=routing[routing.index('fn scene_presentation'):routing.index('/// A committed router')]
    text=text.replace('use exact_scene::{Entry, Rows};','use exact_scene::{Entry, Presentation, Rows};')
    rows=part('route_rows').split('    for (v,span) in rows')[0]
    assert text.count(read('route_input'))==1
    path.write_text(text.replace(read('route_input'),rows+'''
    for url in urls {
        entries.rows.urls.push(ce_bindings::CeSpan{
            first:entries.rows.text.len().try_into().unwrap(),
            count:url.len().try_into().unwrap()});
        entries.rows.text.push_str(url);
    }
    entries.state=ctrl;
    rows.truncate(ctrl[0] as usize);
    entries.rows.visits=rows;
    entries.rows.spans=spans.chunks_exact(3).take(ctrl[0] as usize)
        .map(|s|ce_bindings::CeSpan{first:s[1],count:s[2]}).collect();
''')+'\n'+presentation)
    # The epoch wrapper retains the fallible encode expression, so the
    # publication owner sees its actual result inside the epoch call.
    path=src/'publish.rs'
    path.write_text(publish((stock/'publish.rs').read_text()))
    epoch(src)
    path.write_text(publish_loans(path.read_text()))
    images(src)
    publication(src)
    structure(src)
    for name in ['publication.rs','publication/structure.rs','image_sizes.rs','state.rs','native.rs','publish.rs','routing.rs']:
        path=src/name
        path.write_text(path.read_text().replace('ce_bindings::host::','publish_k::sizes::host::').replace('ce_bindings::','publish_k::'))
