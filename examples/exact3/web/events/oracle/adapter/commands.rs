extern crate event_bindings as k;
use crate::plan::Plan;
use crate::projection::props::{self, idref};
use exact_plan::{Code, Opcode};
use std::{cell::Cell, rc::Rc};

#[derive(Default)]
pub(crate) struct Selection {
    browser: bool,
    dialog: bool,
    close_dialog: bool,
    defer_dialog: bool,
    pub(crate) focus: bool,
    select_text: bool,
    reveal: bool,
    geometry: bool,
    blur: bool,
    event_commands: bool,
    module_command: bool,
    pub(crate) scheme: bool,
    pub(crate) root_font: bool,
    pub window: bool,
    pub(crate) open_window: bool,
    /// True only when a synchronous user-input handler reaches a command requiring
    /// transient user activation (e.g. `openWindow` / `focus`), which a held,
    /// asynchronously replayed click under `data_split` cannot satisfy (`LLP 1243.001` D4).
    activation_gated_handler: bool,
    pub(crate) post_message: bool,
    pub(crate) game_message: bool,
}

impl Selection {
    fn bits(&self) -> u32 {
        k::flags(&[
            self.browser,
            self.dialog,
            self.close_dialog,
            self.defer_dialog,
            self.focus,
            self.select_text,
            self.reveal,
            self.geometry,
            self.blur,
            self.event_commands,
            self.module_command,
            self.scheme,
            self.root_font,
            self.window,
            self.open_window,
            self.activation_gated_handler,
            self.post_message,
            self.game_message,
        ])
    }
    fn ordered(&self) -> bool {
        k::web_commands_ordered(self.bits()).unwrap()
    }
}
pub(crate) fn enabled(plan: &Plan) -> bool {
    let selection = selected(plan);
    k::web_commands_enabled(selection.bits()).unwrap()
}
pub(crate) fn browser(plan: &Plan) -> bool {
    k::web_commands_browser(selected(plan).bits()).unwrap()
}
/// Whether a synchronous handler reaches an activation-requiring browser command
/// (`openWindow` / `focus`). `showModal` requires no transient user activation under the
/// HTML Living Standard and async reply turns (`mutation.then`) run without user activation.
pub(crate) fn requires_sync_activation(plan: &Plan) -> bool {
    selected(plan).activation_gated_handler
}

#[derive(Clone)]
pub(crate) struct HandlerSite {
    event: exact_plan::EventKind,
    node: usize,
    body: Code,
    captures_row: Rc<Cell<bool>>,
}

pub(crate) fn handler_body(
    plan: &Plan,
    census: &mut crate::census::Census,
    scope: &crate::expr::Scope,
    handler: &exact_plan::HandlersRow,
    node: exact_plan::NodesId,
    site: &str,
) -> (String, bool) {
    let flags = selected(plan).bits();
    let requires = |c| {
        k::web_commands_handler(
            flags,
            handler.event as u32,
            node.0,
            plan.action(handler.action).body.offset,
            c,
        )
        .unwrap()
    };
    let command_scope = (requires(0) != 0).then(|| {
        let mut command_scope = if handler.args.len != 0 {
            scope.with_command_args(handler.args)
        } else {
            scope.clone()
        };
        command_scope.command_site = Some(HandlerSite {
            event: handler.event,
            node: node.0 as usize,
            body: plan.action(handler.action).body,
            captures_row: Rc::default(),
        });
        command_scope
    });
    let body = census.action_expression(
        plan,
        handler.action,
        command_scope.as_ref().unwrap_or(scope),
        site,
    );
    let captures_row = command_scope
        .and_then(|scope| scope.command_site)
        .is_some_and(|site| site.captures_row.get());
    (body, requires(captures_row as u8) == 2)
}

fn command_roots(plan: &Plan) -> Vec<Code> {
    if plan.facts.cold_region.is_some() {
        crate::regions::codes(plan)
    } else {
        plan.view_handlers()
            .map(|h| plan.action(h.action).body)
            .chain(
                plan.component_use_actions
                    .iter()
                    .map(|ua| plan.action(ua.target).body),
            )
            .chain(
                plan.mutations
                    .iter()
                    .filter_map(|m| m.then.map(|a| plan.action(a).body)),
            )
            .chain(plan.timers.iter().map(|t| plan.action(t.action).body))
            .chain(plan.facts.replies.actions().map(|id| plan.action(id).body))
            .collect()
    }
}

fn tag(name: &str) -> u32 {
    k::web_commands_tag(name.as_bytes()).unwrap()
}
use crate::event_view::{code, pack, view};

pub(crate) fn walk_query(plan: &Plan, roots: Vec<Code>, query: u32, name: &str) -> (u32, Vec<u32>) {
    let c = code(plan);
    let mut ends = vec![0; c.resources.len() / 7];
    let mut scratch = vec![0; 16];
    let mut ranges = vec![0; c.args.len() + 16];
    loop {
        let n = k::web_commands_resources(
            &c.resources,
            &c.args,
            &c.pages,
            &mut scratch,
            &mut ranges,
            &mut ends,
        )
        .unwrap();
        if n != -1 {
            ranges.truncate(n.try_into().expect("invalid resource table"));
            break;
        }
        let next = (k::grow_len(ranges.len()), k::grow_len(scratch.len()));
        assert_ne!(
            next,
            (ranges.len(), scratch.len()),
            "K slice capacity exhausted"
        );
        ranges.resize(next.0, 0);
        scratch.resize(next.1, 0);
    }
    let roots: Vec<_> = roots.into_iter().map(pack).collect();
    let mut events = vec![];
    let mut sync = vec![];
    let mut modules = vec![];
    if query == 0 {
        for h in plan.view_handlers() {
            events.push(h.event as u8);
            sync.push(pack(plan.action(h.action).body));
        }
        sync.extend(
            plan.component_use_actions
                .iter()
                .map(|ua| pack(plan.action(ua.target).body)),
        );
        modules.extend(
            plan.strings
                .iter()
                .map(|s| plan.facts.modules.has_command(s) as u8),
        );
    }
    let v = if query < 3 {
        view(plan)
    } else {
        Default::default()
    };
    let mut stack = vec![0; roots.len() + 16];
    let mut ops = vec![0; 64];
    loop {
        let n = k::web_commands_walk(
            query,
            c.router,
            plan.facts.worlds.enabled() as u32,
            &plan.code,
            &roots,
            &c.derives,
            &ranges,
            &ends,
            &c.init,
            &v.strs,
            &v.text,
            &modules,
            name.as_bytes(),
            &events,
            &sync,
            &mut stack,
            &mut ops,
        )
        .unwrap();
        if n != -1 {
            let result = u32::try_from(n).expect("invalid plan bytecode");
            let slots = if matches!(query, 3 | 4) {
                ops[..result as usize].iter().map(|i| *i as u32).collect()
            } else {
                Vec::new()
            };
            return (result, slots);
        }
        let next = (k::grow_len(stack.len()), k::grow_len(ops.len()));
        assert_ne!(next, (stack.len(), ops.len()), "K slice capacity exhausted");
        stack.resize(next.0, 0);
        ops.resize(next.1, 0);
    }
}
pub(crate) fn reaches_command(p: &Plan, name: &str) -> bool {
    walk_query(p, command_roots(p), 1, name).0 != 0
}
pub(crate) fn selected<'a>(plan: &'a Plan) -> &'a Selection {
    plan.facts.commands.get_or_init(|| {
        let flags = walk_query(plan, command_roots(plan), 0, "").0;
        Selection {
            browser: flags & (1 << 0) != 0,
            dialog: flags & (1 << 1) != 0,
            close_dialog: flags & (1 << 2) != 0,
            defer_dialog: flags & (1 << 3) != 0,
            focus: flags & (1 << 4) != 0,
            select_text: flags & (1 << 5) != 0,
            reveal: flags & (1 << 6) != 0,
            geometry: flags & (1 << 7) != 0,
            blur: flags & (1 << 8) != 0,
            event_commands: flags & (1 << 9) != 0,
            module_command: flags & (1 << 10) != 0,
            scheme: flags & (1 << 11) != 0,
            root_font: flags & (1 << 12) != 0,
            window: flags & (1 << 13) != 0,
            open_window: flags & (1 << 14) != 0,
            activation_gated_handler: flags & (1 << 15) != 0,
            post_message: flags & (1 << 16) != 0,
            game_message: flags & (1 << 17) != 0,
        }
    })
}
pub(crate) fn handles_key(p: &Plan, h: &exact_plan::HandlersRow) -> bool {
    let command = walk_query(p, vec![p.action(h.action).body], 2, "").0 != 0;
    k::web_commands_handles_key(
        h.event as u32,
        crate::events::key_record(p, h) as u32,
        command as u32,
    )
    .unwrap()
}
pub(crate) fn dialog_command(p: &Plan, i: &exact_plan::bytecode::Instruction) -> bool {
    i.op == Opcode::Command
        && k::web_commands_dialog(tag(p.str(exact_plan::StrId(i.args[0] as u32)))).unwrap()
}
pub(crate) fn prove_row_ids(plan: &Plan) {
    if !selected(plan).dialog {
        return;
    }
    let mut proof = Plan::new(plan);
    proof.idref_sources = plan.idref_sources;
    for (site, node) in plan.view_nodes() {
        if node.handlers.len == 0 || !idref::repeated_site(plan, site) {
            continue;
        }
        let mut scope = idref::site_scope(plan, node.parent, node.arm);
        scope.turns = true;
        for id in node.handlers.iter() {
            let handler = plan.handler(id);
            let body = plan.action(handler.action).body;
            if !k::web_commands_prove(
                selected(plan).bits(),
                node.handlers.len,
                1,
                body_shows_dialog(plan, body) as u32,
            )
            .unwrap()
            {
                continue;
            }
            let mut scope = scope.with_command_args(handler.args);
            let captures_row = Rc::new(Cell::new(false));
            scope.command_site = Some(HandlerSite {
                event: handler.event,
                node: site,
                body,
                captures_row: captures_row.clone(),
            });
            let _ = crate::expr::collect_with_sites(&proof, body, &scope);
            if captures_row.get() {
                plan.facts.dialog_row_handlers.borrow_mut().insert(id.0);
            }
        }
    }
    plan.facts
        .dialog_row_ids
        .replace(proof.facts.dialog_row_ids.into_inner());
    if let Some(copies) = proof.facts.dialog_copies.into_inner() {
        plan.facts.dialog_copies.get_or_init(|| copies);
    }
}

fn body_shows_dialog(plan: &Plan, body: Code) -> bool {
    exact_plan::bytecode::instructions(plan.code(body))
        .flatten()
        .any(|i| dialog_command(plan, &i))
}

fn can_remove_dialog(plan: &Plan, body: Code, dialog: usize) -> bool {
    let writes = walk_query(plan, vec![body], 3, "").1;
    if writes.is_empty() {
        return false;
    }
    let inputs = idref::arms(plan, dialog)
        .into_iter()
        .flat_map(|arm| {
            let region = plan.region(plan.arm(arm).region);
            [region.subject, region.key]
        })
        .collect();
    let reads = walk_query(plan, inputs, 4, "").1;
    k::web_commands_removes(&writes, &reads).unwrap()
}
pub(crate) fn lower(
    plan: &Plan,
    name: &str,
    args: &[String],
    handler: Option<&HandlerSite>,
) -> Result<String, String> {
    let event = handler.map_or(u32::MAX, |h| h.event as u32);
    let query = |m| {
        k::web_commands_lower(
            tag(name),
            args.len() as u32,
            event,
            plan.facts.worlds.enabled() as u32,
            m,
        )
        .unwrap()
    };
    let mut op = query(0);
    let mut first = None;
    if op == 30 {
        first = plan.facts.modules.command(plan, name, args)?;
        op = query(if first.is_some() { 1 } else { 2 });
    }
    let mut scoped = false;
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let target = || {
        k::bytes(|dst| k::web_commands_target(arg(0).as_bytes(), dst))
            .map(|s| String::from_utf8(s).unwrap())
    };
    let error = |code, target: &str| {
        k::text(|dst| k::web_commands_error(code, name.as_bytes(), target.as_bytes(), dst))
    };
    match op {
        1 => return Ok(crate::window_mode::setter(plan, arg(0), arg(1))),
        5 => return crate::world::send(plan, args),
        20..=28 => return Err(error(op, "")),
        8..=10 => {
            if let Ok(id) = target() {
                crate::focus::validate(plan, handler.map(|h| h.node), &id, name)?;
            }
        }
        6 | 7 => {
            let target = target().map_err(|_| error(29, ""))?;
            let dialog =
                idref::command_target(plan, handler.map(|h| h.node), &target, "dialog", name)?;
            scoped = dialog.scoped;
            if scoped {
                let handler = handler.ok_or_else(|| error(32, ""))?;
                if can_remove_dialog(plan, handler.body, dialog.site) {
                    return Err(error(33, &target));
                }
                plan.facts.scoped_dialog.set(true);

                if idref::repeated_site(plan, dialog.site) {
                    handler.captures_row.set(true);
                    plan.facts
                        .dialog_row_ids
                        .borrow_mut()
                        .insert(dialog.site, target.clone());
                    first = Some(idref::instance_id(plan, dialog.site, &target));
                }
            } else {
                plan.facts.unscoped_dialog.set(true);
            }
        }
        _ => {}
    }
    let a = first.as_deref().unwrap_or_else(|| arg(0));
    Ok(k::text(|dst| {
        k::web_commands_call(
            op,
            args.len() as u32,
            scoped as u32,
            selected(plan).ordered() as u32,
            name.as_bytes(),
            a.as_bytes(),
            arg(1).as_bytes(),
            arg(2).as_bytes(),
            arg(3).as_bytes(),
            dst,
        )
    }))
}
pub(crate) fn share_dialog_copies(plan: &Plan, authored: Option<&Plan>) -> Result<(), String> {
    if let Some(authored) =
        authored.filter(|_| k::web_commands_share(selected(plan).bits(), 1).unwrap())
    {
        idref::share_dialog_copies(plan, authored)?;
        plan.facts
            .dialog_row_ids
            .replace(authored.facts.dialog_row_ids.borrow().clone());
        plan.facts
            .dialog_row_handlers
            .replace(authored.facts.dialog_row_handlers.borrow().clone());
    }
    Ok(())
}

#[cfg(test)]
const TURN_MARKERS: [&str; 7] = [
    "/*turn.command-entry*/",
    "/*turn.command-begin*/",
    "/*turn.commands*/",
    "/*turn.effects*/",
    "/*turn.commit*/",
    "/*turn.rollback*/",
    "/*turn.abort*/",
];

#[cfg(test)]
const HELPER: () = ();
#[cfg(test)]
fn stack(_: &(), popovers: bool) -> String {
    k::text(|dst| k::web_commands_helper(popovers as u32, dst))
}
pub(crate) fn popovers(p: &Plan, fragment: bool) -> bool {
    let props = p
        .nodes
        .iter()
        .flat_map(|n| n.bindings.iter())
        .map(|i| {
            let b = p.binding(i);
            ((b.kind as u32) << 16) | b.id as u32
        })
        .collect::<Vec<_>>();
    k::web_commands_popovers(fragment as u32, &props).unwrap()
}
pub(crate) fn transactional(p: &Plan) -> bool {
    k::web_commands_transactional(selected(p).bits(), p.facts.scoped_dialog.get() as u32).unwrap()
}
pub(crate) fn turn_template(p: &Plan, src: &str, popovers: bool) -> Result<String, String> {
    crate::events::patch(
        1,
        selected(p).bits(),
        p.facts.scoped_dialog.get() as u32,
        popovers as u32,
        src,
    )
}
pub(crate) fn wire(
    plan: &Plan,
    mut runtime: String,
    development: bool,
    popovers: bool,
    data_module: bool,
) -> Result<String, String> {
    let selection = selected(plan);
    let scoped = plan.facts.scoped_dialog.get();
    if selection.dialog && plan.facts.cold_region.is_some() {
        return Err("browser Command showModal needs the live dialog transaction".into());
    }

    let timer = scoped
        && !selection.ordered()
        && plan
            .timers
            .iter()
            .any(|t| body_shows_dialog(plan, plan.action(t.action).body));
    let flags = k::flags(&[
        scoped,
        plan.facts.cold_region.is_some(),
        plan.facts.unscoped_dialog.get(),
        timer,
        development,
        popovers,
        data_module,
    ]);
    if (scoped || selection.ordered()) && data_module {
        runtime = module_turn(&runtime)?;
    }
    let mut script =
        k::text(|dst| k::web_commands_emit(selection.bits(), flags, runtime.as_bytes(), dst));
    if transactional(plan) {
        for (from, to) in [
            (
                "function complete(capability,reply){",
                "function complete(capability,reply){if(dialogBusy){queueMicrotask(()=>complete(capability,reply));return 'Queued';}",
            ),
            (
                "function deliver(capability,reply){",
                "function deliver(capability,reply){if(dialogBusy){queueMicrotask(()=>deliver(capability,reply));return 'Queued';}",
            ),
            (
                "function land(){",
                "function land(){if(dialogBusy){queueMicrotask(land);return 'Queued';}",
            ),
        ] {
            if script.contains(from) {
                script = crate::active::events::replace_once(&script, from, to)?;
            }
        }
    }
    Ok(script)
}

fn module_turn(runtime: &str) -> Result<String, String> {
    crate::active::events::replace_once(
        runtime,
        "function turn(body",
        "function commitBrowserTurn(body",
    )
}

#[derive(Clone)]
pub(crate) struct SchemeCookie {
    pub name: String,
    pub path: Option<String>,
}

pub(crate) fn scheme_path(p: &Plan) -> Result<Option<String>, String> {
    let mut patterns = p
        .routes
        .iter()
        .filter(|r| !r.notfound)
        .map(|r| p.str(r.pattern));
    let Some(first) = patterns.next() else {
        return Ok(None);
    };
    let mut prefix = first;
    for s in std::iter::once(first).chain(patterns) {
        let n = k::web_commands_path(prefix.as_bytes(), s.as_bytes()).unwrap();
        prefix = &prefix[..usize::try_from(n).unwrap()];
    }
    let mut scratch = vec![
        0;
        prefix
            .len()
            .saturating_mul(12)
            .saturating_add(64)
            .min(u32::MAX as usize)
    ];
    k::bytes(|dst| k::web_commands_canonical(prefix.as_bytes(), &mut scratch, dst))
        .map(|b| Some(String::from_utf8(b).unwrap()))
        .map_err(|_| "setScheme needs an app base path without a cookie attribute delimiter".into())
}
pub(crate) fn scheme_head(cookie: Option<&SchemeCookie>) -> String {
    let name = cookie
        .map(|c| crate::sanitize::escape_inline_script(&c.name))
        .unwrap_or_default();
    k::text(|dst| k::web_commands_head(name.as_bytes(), cookie.is_some() as u32, dst))
}
pub(crate) fn scheme_turn(
    p: &Plan,
    mut template: String,
    cookie: Option<&SchemeCookie>,
) -> Result<String, String> {
    let enabled = selected(p).scheme;
    let cold = p.facts.cold_region.is_some();
    for (i, hook) in [
        "/*scheme.release*/return verdict='Accepted';",
        "/*scheme.begin*/",
        "/*scheme.release*/",
        "/*scheme.abort*/",
    ]
    .into_iter()
    .enumerate()
    {
        let code =
            k::text(|dst| k::web_commands_scheme(enabled as u32, cold as u32, i as u32, dst));
        if i != 0 || !code.is_empty() {
            template = crate::events::replace_once(&template, hook, &code)?;
        }
    }
    if !enabled {
        return Ok(template);
    }
    let c = cookie.ok_or("setScheme needs the app's document and its scheme cookie")?;
    let key = format!("{}=", c.name);
    Ok(k::text(|dst| {
        k::web_commands_cookie(
            key.as_bytes(),
            c.path.as_deref().unwrap_or("").as_bytes(),
            c.path.is_some() as u32,
            template.as_bytes(),
            dst,
        )
    }))
}
