    use crate::preflight::transport::target_packet;
    use crate::targets_binding::{write, Fields};
    let packet = target_packet(plan, target, None);
    let pass = cli_k::cli_module_targets_check_plan_target;
    let lookup = write(&packet, pass);
    let mut fields = Fields(&lookup);
    let mut replies = Vec::new();
    while !fields.0.is_empty() {
        replies.push(declaration(&fields.read(), &fields.read()).unwrap_or_default());
    }
    let bytes = write(&target_packet(plan, target, Some(&replies)), pass);
    let word = |p| u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
    let field = |p| Fields(&bytes[word(p)..]).read();
    let end = bytes.len() - 4;
    let count = word(end);
    let mut errors = Vec::with_capacity(count);
    let saved = std::cell::LazyCell::new(|| encoded_use(plan, input).unwrap_or_default());
    for at in (end - 24 * count..end).step_by(24) {
        let module = &plan.modules[word(at + 12)];
        let name = plan.str(plan.sources[module.source.0 as usize].name);
        let location = match sources {
            Some(sources) => module_use(sources, name),
            None => saved.get(name).cloned(),
        };
        let (file, [line, col, end]) = location.unwrap_or_else(|| (input.into(), [0; 3]));
        assert_eq!(field(at), "use");
        let mut error = name_error(&field(at+4), field(at+8), Span::at(line, col, end, 0));
        error.file = Some(file.into());
        errors.push(error);
    }
    errors.is_empty().then_some(()).ok_or(errors)
