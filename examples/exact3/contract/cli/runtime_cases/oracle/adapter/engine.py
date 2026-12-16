"""Install only the three exercised dispatch, command and action hooks."""
from pathlib import Path

def install(root):
    src=root/'engine/core-engine/src'
    path=src/'style_snapshot/mod.rs'
    code=path.read_text()
    old='        self.kernel_to_core.get(&view).copied().unwrap_or(view)'
    assert code.count(old)==1
    path.write_text(code.replace(old,'''        let mut pairs = Vec::new();
        for (&key, &node) in &self.kernel_to_core {
            pairs.extend([node,key,0,0]);
        }
        runtime_engine::ce_dev_style_snapshot_map_back(&pairs,view).unwrap()'''))
    path=src/'style_snapshot/harness.rs'
    source=path.read_text()
    template=Path('../../../engine/core-engine/snapshot/oracle/adapter/dispatch.rs').read_text()
    for name,resolve,diagnostic in [
        ('dispatch_node_event','self.view.numbers.resolve(&session.reader(), node)','"unknown node {node}"'),
        ('dispatch_test_id_event','session.target(test_id)','"unknown testId `{test_id}`"')]:
        new=(template.replace('RESOLVE',resolve).replace('DIAGNOSTIC',diagnostic)
             .replace('FUNCTION','ce_'+name).replace('snapshot_abi::harness::','runtime_engine::'))
        i=source.index('        let slot = {',source.index('pub fn '+name+'('))
        source=source[:i]+new.rstrip()+source[source.index('\n    }',i):]
    i=source.index('        self.session',source.index('pub fn drain_session_commands('))
    source=source[:i]+'''        match runtime_engine::ce_drain_session_commands(self.session.is_some()).unwrap() {
            1 => self.session.as_mut().unwrap().drain_commands(),
            0 => Vec::new(),
            _ => unreachable!(),
        }'''+source[source.index('\n    }',i):]
    path.write_text(source)
    path=src/'origin_hooks.rs'
    source=path.read_text()
    start=source.index('        let Some(id)',source.index('pub fn act_by_name('))
    end=source.index('        let prev_router',start)
    path.write_text(source[:start]+'''        let mut names = Vec::new();
        let mut rows = Vec::new();
        for a in self.plan.actions.iter() {
            let key = self.plan.str(a.name);
            rows.extend([0u32, names.len().try_into().unwrap(), key.len().try_into().unwrap()]);
            names.extend_from_slice(key.as_bytes());
        }
        let id = runtime_engine::ce_snapshot_named(&rows, &names, name.as_bytes(), false)
            .unwrap().checked_sub(1).map(exact_plan::ActionsId)
            .ok_or_else(|| format!("unknown action {name}"))?;
'''+source[end:])
