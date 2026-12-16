fn tag(field: Field) -> u32 {
    use exact_core::scene_delta::StringProperty;
    match field {
        Field::Column(..) => 1,
        Field::String(StringProperty::Value) => 7,
        Field::String(StringProperty::SemanticTag) => 8,
        Field::String(_) => 2,
        Field::Role => 3,
        Field::Heading => 4,
        Field::Style(..) => 5,
        Field::Border { .. } => 6,
        Field::HostStyle(_) => 9,
        _ => 0,
    }
}

pub(super) fn publish<const SELECT: u32>(
    columns: Option<&'static crate::ColumnLink>,
    field: Field,
    turn: &mut Turn<'_>,
    names: &mut exact_core::scene_names::Names,
    id: SlotId,
    value: Option<&Value>,
    journal: Option<&mut Vec<String>>,
) -> Result<(), CoreFault> {
    use crate::styles::ffi;
    use exact_core::scene_delta::Operand;
    let (kind, n) = match value {
        None => (0, 0.),
        Some(Value::Option(None)) => (1, 0.),
        Some(Value::Bool(_)) => (2, 0.),
        Some(Value::Number(n)) => (3, *n),
        Some(v) if v.as_str().is_some() => (4, 0.),
        _ => (5, 0.),
    };
    let code = ffi::cp_field_publish(tag(field), kind, n,
        SELECT & crate::CARRIED != 0, columns.is_some()).unwrap();
    let mut buf = [0u8; 350];
    let operand = match code {
        0 => None,
        1 => {
            let Field::Column(column, kind) = field else { unreachable!() };
            let link = columns.unwrap();
            return (link.publish)(link.store, turn, id, column, kind, value).map(drop);
        }
        2 | 3 => {
            if let Some(journal) = journal {
                let name = crate::support::named(field).unwrap_or("property");
                let mut msg = vec![0; name.len() + 64];
                let len = ffi::cp_field_diagnostic(code, name.as_bytes(), &mut msg).unwrap();
                msg.truncate(usize::try_from(len).unwrap());
                journal.push(String::from_utf8(msg).unwrap());
            }
            None
        }
        4 => Some(Operand::Level(n as u32)),
        5 => {
            let Some(Value::Bool(b)) = value else { unreachable!() };
            Some(Operand::Bool(*b))
        }
        6 => {
            let len = ffi::cp_field_number(n.to_bits(), &mut buf).unwrap();
            Some(Operand::Text(core::str::from_utf8(&buf[..len as usize]).unwrap()))
        }
        7 => Some(Operand::Number(n)),
        8 => return Err(CoreFault::InvalidPlan),
        9 => Some(Operand::Text(value.unwrap().as_str().unwrap())),
        10 => return Err(CoreFault::TypeMismatch),
        _ => unreachable!(),
    };
    if SELECT & crate::STYLED != 0 {
        field.publish(turn, names, id, operand, ROLES)
    } else {
        field.publish_selected::<false>(turn, names, id, operand, ROLES)
    }?;
    #[cfg(exact_native)]
    match ffi::cp_field_dialog(tag(field), true, value.and_then(Value::as_str).unwrap_or("").as_bytes()).unwrap() {
        0 => (),
        code => turn.dialog_block(id, code == 2)?,
    }
    Ok(())
}

pub(super) fn valid_level(n: f64) -> bool {
    crate::styles::ffi::cp_field_valid_level(n).unwrap()
}

pub(super) fn repeated<'a, const SELECT: u32>(
    plan: &'a exact_plan::Plan,
    columns: Option<&'static crate::ColumnLink>,
    paint: Option<&'a crate::paint::PaintRows>,
    descriptions: Option<&'static crate::regions::DescriptionMargins>,
) -> impl Fn(Field, &mut Turn<'_>, SlotId, Option<&Value>) -> Result<(), CoreFault> + Copy + 'a {
    move |field, turn, node, value| {
        let decl = if let Field::HostStyle(_) = field { turn.declaration(node) } else { None };
        match crate::styles::ffi::cp_field_repeated(tag(field), SELECT & crate::PROPERTY_WORDS != 0,
            descriptions.is_some(), decl.is_some(), paint.is_some()).unwrap() {
            0 => (),
            1 => (descriptions.unwrap().mount)(plan, turn, node, value)?,
            2 => {
                let Field::HostStyle(style_id) = field else { unreachable!() };
                return paint.unwrap().publish_host_style(plan, decl.unwrap(), style_id,
                    value.unwrap_or(&Value::Option(None)), turn, node);
            }
            8 => return Err(CoreFault::InvalidPlan),
            _ => unreachable!(),
        }
        publish::<SELECT>(columns, field, turn, &mut Default::default(), node, value, None)
    }
}
