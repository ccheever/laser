pub(super) fn check_command(
    name: &str,
    args: &[Expr],
    scope: &Scope,
    shapes: &Shapes,
    component: &str,
    span: Span,
) -> Result<(), TypeError> {
    let mut q = crate::arg_input::Args::new(name, args, shapes);
    loop {
        let (code, message) = text(
            k::ct_checks_command,
            &q.p,
            name,
            &q.names,
            component,
            &q.owner,
        );
        match code {
            0 => return Ok(()),
            200 => return crate::frame_commands::command_args(name, args, scope, shapes, span),
            201 => return crate::selection::popover_args(name, args, scope, shapes, span),
            202 => return crate::routes::check_open_window(args, scope, shapes, span),
            203 => return crate::media::command_args(name, args, scope, shapes, span),
            204 => return crate::selection::selection_range_args(args, scope, shapes, span),
            205 => return crate::selection::range_text_args(args, scope, shapes, span),
            206 => return crate::strings::set_locale_args(args, scope, shapes, span),
            n if n >> 31 == 1 => {
                let i = (n & 0x7fff_ffff) as usize;
                let t = infer(q.items[i], scope, shapes)?;
                q.reply(i, &t, shapes);
            }
            other => {
                let at = (other >> 8) as usize;
                return Err(TypeError {
                    id: crate::arg_input::IDS[(other & 255) as usize],
                    message,
                    span: if at == 0 {
                        span
                    } else {
                        q.items[at - 1].span()
                    },
                });
            }
        }
    }
}
