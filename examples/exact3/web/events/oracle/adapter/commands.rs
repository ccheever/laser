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
pub(crate) fn reaches_command(p: &Plan, name: &str) -> bool {
    reached(p, command_roots(p))
        .any(|v| k::web_commands_reaches(v.as_bytes(), name.as_bytes()).unwrap())
}
pub(crate) fn selected<'a>(plan: &'a Plan) -> &'a Selection {
    plan.facts.commands.get_or_init(|| {
        let close = plan
            .view_handlers()
            .any(|h| h.event == exact_plan::EventKind::Close);
        let mut flags = k::web_commands_defer(close as u32, 0, 0).unwrap();
        let roots = command_roots(plan);
        if let Some(router) = plan.router {
            for &body in &roots {
                let shows = reached(plan, vec![body]).any(|v| tag(v) == 6);
                let stores = shows
                    && crate::active::access(plan, body, Opcode::StoreSlot).contains(&router.0);
                flags |= k::web_commands_defer(0, shows as u32, stores as u32).unwrap();
            }
        }
        for op in crate::active::walk(plan, roots) {
            if op.op == Opcode::Call
                && matches!(
                    exact_plan::Stdlib::from_wire(op.args[0] as u8),
                    Some(exact_plan::Stdlib::Frame | exact_plan::Stdlib::Measure)
                )
            {
                flags |= k::web_commands_select(16, 0, 0).unwrap();
            }
            if op.op == Opcode::Command {
                let name = plan.str(exact_plan::StrId(op.args[0] as u32));
                flags |= k::web_commands_select(
                    tag(name),
                    plan.facts.worlds.enabled() as u32,
                    plan.facts.modules.has_command(name) as u32,
                )
                .unwrap();
            }
        }
        let sync_handler_codes: Vec<Code> = plan
            .view_handlers()
            .filter(|h| {
                matches!(
                    h.event,
                    exact_plan::EventKind::Press | exact_plan::EventKind::Submit
                )
            })
            .map(|h| plan.action(h.action).body)
            .chain(
                plan.component_use_actions
                    .iter()
                    .map(|ua| plan.action(ua.target).body),
            )
            .collect();

        let active =
            reached(plan, sync_handler_codes).any(|v| k::web_commands_activation(tag(v)).unwrap());
        flags |= (active as u32) << 15;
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
fn reached<'a>(plan: &'a Plan, codes: Vec<Code>) -> impl Iterator<Item = &'a str> {
    crate::active::walk(plan, codes)
        .into_iter()
        .filter(|i| i.op == Opcode::Command)
        .map(|i| plan.str(exact_plan::StrId(i.args[0] as u32)))
}
pub(crate) fn handles_key(p: &Plan, h: &exact_plan::HandlersRow) -> bool {
    let command = reached(p, vec![p.action(h.action).body]).any(|n| matches!(tag(n), 13 | 14));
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
    let writes = crate::active::access(plan, body, Opcode::StoreSlot);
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
    let reads = crate::active::walk(plan, inputs)
        .iter()
        .filter(|i| i.op == Opcode::LoadSlot)
        .map(|i| i.args[0] as u32)
        .collect::<Vec<_>>();
    k::web_commands_removes(&writes.iter().copied().collect::<Vec<_>>(), &reads).unwrap()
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
    match op{
        1=>return Ok(crate::window_mode::setter(plan,arg(0),arg(1))),
        5=>return crate::world::send(plan,args),
        20=>return Err("setScheme needs light, dark or system".into()),
        21=>return Err("setMode needs an axis and a value".into()),
        22=>return Err("openWindow needs a url and optional reuse flag".into()),
        23=>return Err("postMessage needs a command string and a surface target".into()),
        24=>return Err("`copyText(value)` needs the `clipboard.write` grant in app.json.".into()),
        25=>return Err(format!("browser Command {name} needs one element id")),
        26=>return Err("browser Command blur takes at most one element id".into()),
        27=>return Err(format!("browser Command {name} needs its declared web lowering; use a supported browser command")),
        28=>return Err(format!("browser Command {name} needs one target id")),
        8..=10=>if let Ok(id)=target(){crate::focus::validate(plan,handler.map(|h|h.node),&id,name)?;},
        6|7=>{
            let target=target().map_err(|_|format!("browser Command {name} needs a constant target id. Pass a literal id or a component prop that expands to one."))?;
            let dialog=idref::command_target(plan,handler.map(|h|h.node),&target,"dialog",name)?;
            scoped=dialog.scoped;
            if scoped{
        let handler = handler.ok_or_else(|| {
            format!("browser Command {name} in a dialog copy needs its own handler")
        })?;
        if can_remove_dialog(plan, handler.body, dialog.site) {
            let operation = if name == "close" {
                "closing"
            } else {
                "opening"
            };
            return Err(format!("browser Command {name} target {target:?} may be removed by this handler. Keep its arm and row unchanged while {operation} it."));
        }
        plan.facts.scoped_dialog.set(true);

                if idref::repeated_site(plan,dialog.site){
                    handler.captures_row.set(true);
                    plan.facts.dialog_row_ids.borrow_mut().insert(dialog.site,target.clone());
                    first=Some(idref::instance_id(plan,dialog.site,&target));
                }
            }else{plan.facts.unscoped_dialog.set(true);}
        }
        _=>{}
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
    let mut result = src.to_string();
    for (i, hook) in TURN_MARKERS.into_iter().enumerate() {
        let code = k::text(|dst| {
            k::web_commands_turn(
                selected(p).bits(),
                p.facts.scoped_dialog.get() as u32,
                popovers as u32,
                i as u32,
                dst,
            )
        });
        result = crate::events::replace_once(&result, hook, &code)?;
    }
    Ok(result)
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
    let mut scratch = vec![0; 64 + prefix.len() * 12];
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
