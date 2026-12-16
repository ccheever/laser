// The plan, selected providers and editable turn stay borrowed through
// the terminal command, including any fault from a preceding provider.
fn repeated_call<const SELECT: u32>(
    plan: &exact_plan::Plan,
    columns: Option<&'static crate::ColumnLink>,
    paint: Option<&crate::paint::PaintRows>,
    descriptions: Option<&'static crate::regions::DescriptionMargins>,
    field: Field,
    turn: &mut Turn<'_>,
    node: SlotId,
    value: Option<&Value>,
) -> Result<(), CoreFault> {
    let (kind, style) = match field {
        Field::String(exact_core::scene_delta::StringProperty::SemanticTag) => (1, None),
        Field::HostStyle(id) => (2, Some(id)),
        _ => (0, None),
    };
    let mut declaration = None;
    let mut fault = None;
    let mut phase = 0;
    loop {
        phase = crate::cp_port::ffi::cp_links_repeated(
            SELECT, phase, kind, descriptions.is_some(), declaration.is_some(),
            paint.is_some(), value.is_some(), fault.is_some(),
        ).unwrap();
        let result = match phase {
            1 => (descriptions.unwrap().mount)(plan, turn, node, value),
            2 => {
                declaration = turn.declaration(node);
                continue;
            }
            3 | 4 => {
                let none = Value::Option(None);
                let loan = if phase == 3 { value.unwrap() } else { &none };
                paint.unwrap().publish_host_style(
                    plan, declaration.unwrap(), style.unwrap(), loan, turn, node,
                )
            }
            5 => publish::<SELECT>(
                columns, field, turn, &mut Default::default(), node, value, None,
            ),
            6 => return Ok(()),
            7 => return Err(CoreFault::InvalidPlan),
            8 => return Err(fault.unwrap()),
            _ => panic!("invalid repeated field command"),
        };
        fault = result.err();
    }
}
