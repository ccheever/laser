// Run every public adapter entry with a fresh call trace. A correct
// answer alone cannot distinguish an adapter from a stock fallback.
use crate::{adapter, code, queries, stock, CALLS, GUARD_CALLS, PAGINATED};
use exact_plan::*;
use std::sync::atomic::Ordering::Relaxed;

fn dispatch(op: u32) -> u64 {
    32 | (1 << (6 + op))
}

pub fn compare(commands: &Plan, fallback: &str) {
    // The same expression runs against both implementations, including
    // iterator consumption and callbacks. Each negative control replaces
    // just one call with the stock expression and keeps the answer intact.
    macro_rules! compare {
        ($reference:ident, $implementation:ident, $name:ident, $mask:expr, |$m:ident| $body:expr) => {{
            let name = stringify!($name);
            let expected = {
                use $reference as $m;
                $body
            };
            CALLS.store(0, Relaxed);
            let actual = if fallback == name {
                use $reference as $m;
                $body
            } else {
                use $implementation as $m;
                $body
            };
            assert_eq!(expected, actual, "adapter answer {name}");
            let mask = CALLS.swap(0, Relaxed);
            assert_eq!(mask, $mask, "missing K call for {name}");
            println!("entry {name} {mask}");
        }};
    }
    macro_rules! binding {
        ($name:ident, $op:expr, |$m:ident| $body:expr) => {
            compare!(code, adapter, $name, dispatch($op), |$m| $body)
        };
    }
    macro_rules! query {
        ($name:ident, $op:expr, |$m:ident| $body:expr) => {
            compare!(stock, queries, $name, dispatch($op), |$m| $body)
        };
    }
    let p = &contract::compile(include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/tests/fixtures/optional-display.contract"
    )))
    .unwrap();
    let node = p.nodes.iter().next().unwrap();
    let b = p
        .bindings
        .iter()
        .find(|b| b.kind == BindingKind::Style && b.id == 31)
        .unwrap();
    let bytes = &[1, 1, 40];
    compare!(code, adapter, walk, 1, |m| {
        let mut trace = Vec::new();
        m::Scan::default().walk(bytes, |i| {
            trace.push((i.op, i.operand, i.second, i.third, i.string, i.function));
        });
        trace
    });
    compare!(
        code,
        adapter,
        literal,
        2,
        |m| match m::Scan::default().literal(bytes) {
            Ok(m::Value::Bool(value)) => value,
            other => panic!("expected a Boolean literal, got {other:?}"),
        }
    );
    compare!(code, adapter, valid_guard_flow, 4, |m| m::valid_guard_flow(
        &[33, 255, 40]
    ));
    compare!(code, adapter, guard_call, 8, |m| m::guard_call(
        &b,
        Opcode::Call,
        278
    ));

    let module = ModulesRow {
        source: SourcesId(0),
        extension: StrId(0),
        package: StrId(0),
        declared: StrId(0),
        send: false,
        live: false,
        request: StrId(0),
        sync: StrId(0),
        substitute: StrId(0),
    };
    let mut modules = Plan::default();
    modules.strings.push("alias");
    modules.sources.push(SourcesRow {
        name: StrId(0),
        ty: TypesId(0),
        params: SourceParamsRange::default(),
    });
    modules.types.push(TypesRow {
        kind: TypeKind::Unit,
        name: StrId(0),
        elem: None,
        fields: FieldsRange::default(),
    });
    binding!(native_action_entries, 0, |m| m::native_action_entries(p)
        .collect::<Vec<_>>());
    binding!(clipboard_module, 1, |m| m::clipboard_module(
        &modules, &module
    ));
    binding!(clipboard_command, 2, |m| m::clipboard_command(
        p, "copyText"
    ));
    binding!(clipboard_writer_required, 3, |m| {
        m::clipboard_writer_required(p)
    });
    binding!(admit_clipboard, 4, |m| {
        let mut required = None;
        let ok = m::admit_clipboard::<true>(
            p,
            m::ClipboardSite::Command("copyText"),
            false,
            &mut required,
        );
        (ok, required)
    });
    binding!(derive_order, 5, |m| m::derive_order::<true, PAGINATED>(
        p, true
    ));
    binding!(derive_evaluation_order, 6, |m| m::derive_evaluation_order(
        p
    ));
    binding!(resource_evaluation_order, 7, |m| {
        m::resource_evaluation_order(p)
    });
    binding!(optional_displays, 8, |m| m::optional_displays(p));
    binding!(display_toggles, 9, |m| m::display_toggles(p));
    binding!(binding_literal_value, 10, |m| m::binding_literal_value(
        p, &b
    ));
    binding!(binding_closed_values, 11, |m| {
        let mut values = Vec::new();
        let ok = m::binding_closed_values(p, &b, |v| Some(values.push(v)));
        (ok, values)
    });
    binding!(binding_values, 12, |m| {
        let mut values = Vec::new();
        let ok = m::binding_values::<0>(p, &b, false, true, |v| Some(values.push(v)));
        (ok, values)
    });
    binding!(closed_values, 12, |m| {
        let mut values = Vec::new();
        let ok = m::closed_values(p, &b, |v| Some(values.push(v)));
        (ok, values)
    });
    binding!(guarded_values, 12, |m| {
        let mut values = Vec::new();
        let ok = m::guarded_values::<GUARD_CALLS>(p, &b, |v| Some(values.push(v)));
        (ok, values)
    });
    binding!(literal_numbers, 13, |m| m::literal_numbers(p, &b));
    binding!(word_domain, 14, |m| {
        let mut words = Vec::new();
        let ok = m::word_domain::<true>(p, &b, |v| {
            words.push(v.to_owned());
            true
        });
        (ok, words)
    });
    binding!(closed_words, 14, |m| {
        let mut words = Vec::new();
        let ok = m::closed_words(p, &b, |v| words.push(v.to_owned()));
        (ok, words)
    });
    binding!(closed_string_words, 14, |m| {
        let mut words = Vec::new();
        let ok = m::closed_string_words(p, &b, |v| words.push(v.to_owned()));
        (ok, words)
    });
    binding!(active_press_cue, 15, |m| m::active_press_cue(p, &b));
    binding!(has_press_action, 16, |m| m::has_press_action(p, &node));
    binding!(local_display_guard, 17, |m| m::local_display_guard::<true>(
        p, &b
    ));
    binding!(value_expr, 18, |m| m::value_expr(p, &b));
    binding!(offset_values, 19, |m| {
        let values = std::cell::RefCell::new(Vec::new());
        let ok = m::offset_values(p, &b, false, |v| Some(values.borrow_mut().push(v.clone())));
        (ok, values.into_inner())
    });
    binding!(string_choice, 20, |m| m::string_choice(p, &b));
    binding!(external_slot, 22, |m| m::external_slot(p, SlotsId(0)));

    compare!(stock, queries, any_command, dispatch(23) | 16, |m| {
        let mut calls = Vec::new();
        let hit = m::any_command(commands, |name, argc| {
            calls.push((name.to_owned(), argc));
            name == "haptic"
        });
        (hit, calls)
    });
    query!(root_font_command_required, 23, |m| {
        m::root_font_command_required(commands)
    });
    query!(dialog_commands_required, 23, |m| {
        m::dialog_commands_required(commands)
    });
    query!(haptic_commands_required, 23, |m| {
        m::haptic_commands_required(commands)
    });
    query!(list_seek_required, 23, |m| m::list_seek_required(commands));
    query!(needs_dialogs, 24, |m| m::needs_dialogs(p));
    query!(back_guards_required, 25, |m| m::back_guards_required(p));
    query!(app_source_names, 26, |m| m::app_source_names(&modules)
        .collect::<Vec<_>>());
    query!(app_sources, 26, |m| m::app_sources(&modules));
    query!(has_app_sources, 26, |m| m::has_app_sources(&modules));
    query!(never_wakes, 27, |m| m::never_wakes(p));
    query!(surface_resource_reads, 28, |m| m::surface_resource_reads(
        p,
        [b.expr].into_iter()
    ));
}
