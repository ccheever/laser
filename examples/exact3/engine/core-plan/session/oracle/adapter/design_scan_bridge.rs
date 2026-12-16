        let mut cursor = [0; 4];
        let mut fact = 0;
        let mut first = 0;
        let mut id = exact_plan::BindingsId(0);
        let mut binding = None;
        let mut rule = None;
        let mut literal = None;
        let mut field = None;
        let mut fault = None;
        loop {
            let code = port::native::ffi::cp_session_design_scan(
                stateful, run.is_some(), p.surface == "terminal", mounted_slots.len() as u64,
                fact, &mut cursor,
            ).unwrap();
            fact = 0;
            match code {
                0 => break,
                1 => {
                    let node = p.node(mounted_slots[cursor[1] as usize].1);
                    first = node.bindings.start;
                    fact = u64::from(node.bindings.len);
                }
                2 => {
                    id = exact_plan::BindingsId(first + cursor[2] as u32);
                    let b = p.binding(id);
                    fact = u64::from(b.kind == exact_plan::BindingKind::Style);
                    binding = Some(b);
                }
                3 | 4 => {
                    let b = binding.as_ref().unwrap();
                    rule = if code == 3 { crate::rule_of(b, links.selected_columns::<SELECT>()) }
                        else { crate::terminal::lookup(&crate::binding_name(b)) };
                    fact = u64::from(rule.is_some());
                }
                5 => {
                    let b = binding.as_ref().unwrap();
                    let row = rule.unwrap();
                    literal = crate::code::Scan::default().literal(p.code(b.expr)).ok();
                    field = row.field(b.written);
                    fact = u64::from(literal.is_some())
                        | (u64::from(matches!(row.style(), Some(P::DISPLAY))) << 1)
                        | (u64::from(matches!(row.style(), Some(P::GRID_COLUMNS))) << 2)
                        | (u64::from(field.is_some()) << 3);
                }
                6 => {
                    let slot = mounted_slots[cursor[1] as usize].0;
                    match translate::binding::<SELECT>(
                        p, binding.as_ref().unwrap(), rule.unwrap(), literal.take().unwrap(), links,
                    ) {
                        Some(translate::Binding::Style(id, v) | translate::Binding::Linked(id, v)) =>
                            updates.push((slot, id, Some(exact_core::style_ir::StyleOperand::Value(v)))),
                        Some(translate::Binding::Clear(id)) => updates.push((slot, id, None)),
                        _ => (),
                    }
                }
                7 => {
                    let (slot, _, ctx) = &mounted_slots[cursor[1] as usize];
                    let field = field.unwrap();
                    let evaluate = || {
                        let body = lower(p.code(binding.as_ref().unwrap().expr))?;
                        let mut image = Image::<DATA>::new(self.state.as_ref().unwrap(), &changes);
                        if let Some(ctx) = ctx { image.context = ctx.clone(); }
                        let (mut value, theme) = port::initial(
                            field, run.unwrap()(&body, p, &mut image), links.theme.is_some(),
                        ).map_err(|e| format!("binding {}: {e:?}", id.0))?;
                        if theme {
                            value = Some((links.theme.unwrap().themed)(p, field, value.unwrap()));
                        }
                        Ok::<_, String>(value)
                    };
                    match evaluate() {
                        Ok(value) => dynamic.push((*slot, field, value)),
                        Err(e) => { fault = Some(e); fact = 1; }
                    }
                }
                8 => return Err(fault.unwrap()),
                _ => panic!("design binding request {code}"),
            }
        }
