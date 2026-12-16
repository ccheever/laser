fn publication_notes<'a>(original: &str, findings: impl ExactSizeIterator<Item=(&'a str,&'a str)>,
    control: &str, layout: impl Iterator<Item=&'a str>) -> String {
    let mut data=Vec::new();
    let mut ends=Vec::new();
    let count=findings.len().try_into().unwrap();
    for text in findings.flat_map(|(id,message)|[id,message]).chain(layout) {
        data.extend_from_slice(text.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    crate::embed_build::render(|dst| publication::web_publication_notes(
        original.as_bytes(), &data, &ends, count, control.as_bytes(), dst).unwrap())
}
