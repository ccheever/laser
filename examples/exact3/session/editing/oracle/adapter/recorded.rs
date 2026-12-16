fn edit_recorded_failure(moved: bool, reason: &str) -> String {
    let mut dst = vec![0; reason.len() + 128];
    let len = k::ses_edit_recorded_failure(moved, reason.as_bytes(), &mut dst).unwrap();
    dst.truncate(len.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

fn parse(text: &str) -> Result<File, Refusal> {
    contract_syntax::parse(text)
        .map_err(|e| Refusal::Compile(edit_recorded_failure(false, &e.message)))
}

fn edit_authored_node(
    file: &File,
    text: &str,
    recorded: bool,
    first: u32,
    col: u32,
) -> Option<Span> {
    let row = k::ses_edit_authored_node(
        &edit_node_words(file),
        text.as_bytes(),
        recorded,
        first,
        col,
    )
    .unwrap();
    nodes(file)
        .nth(usize::try_from(row).unwrap().checked_sub(1)?)
        .map(Node::span)
}

fn declaration_at(text: &str, file: &File, place: &Place) -> Option<Span> {
    edit_authored_node(file, text, true, place.start, 0)
}

fn element_at(file: &File, line: usize, col: usize) -> Option<Span> {
    edit_authored_node(file, "", false, line.try_into().ok()?, col.try_into().ok()?)
}

pub fn apply<'a>(
    text: &str,
    test_id: &str,
    property: &str,
    value: impl Into<StyleChange<&'a str>>,
) -> Result<(String, Vec<String>), Refusal> {
    let file = parse(text)?;
    let mut targets = Targets::default();
    targets.read(Path::new("app.contract"), &file, test_id);
    let target = targets.select(test_id, |p| p.display().to_string(), true)?;
    apply_to(
        text,
        file,
        target.head,
        test_id,
        property,
        value.into(),
        None,
        None,
    )
    .map(|(after, diff, _, _)| (after, diff))
}

pub(crate) fn replay_at(
    text: &str,
    place: &Place,
    test_id: &str,
    property: &str,
    value: &StyleChange,
) -> Result<String, Refusal> {
    let file = parse(text)?;
    let head = declaration_at(text, &file, place)
        .ok_or_else(|| Refusal::Target(edit_recorded_failure(true, "")))?;
    apply_to(
        text,
        file,
        head,
        test_id,
        property,
        value.into(),
        None,
        None,
    )
    .map(|result| result.0)
}
