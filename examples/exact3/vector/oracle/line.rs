// Shared by the original geometry reader and the overlaid line adapter.
fn line_input() -> BTreeMap<PropId,String> {
    use PropId::*;
    [(X1,"1.25px"),(Y1,"-2.5"),(X2,"37"),(Y2,"8.75px")]
        .map(|(key, value)| (key, value.to_owned())).into()
}
