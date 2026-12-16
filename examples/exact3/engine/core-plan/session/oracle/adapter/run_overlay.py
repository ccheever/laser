"""Install the K evaluator dispatcher after the image and timer projections."""
from pathlib import Path
import shutil


def install_run(state, directory):
    shutil.copyfile(Path(__file__).with_name("run_bridge.rs"), directory / "run_bridge.rs")

    def rewrite(path, old, new, count=1):
        source = path.read_text()
        assert source.count(old) == count, (path, old)
        path.write_text(source.replace(old, new))

    rewrite(state, '    run: Option<crate::RunLink>,', '    run: port::RunProvider,', 2)
    rewrite(state, '                state.run,', '                state.run.select(0).unwrap(),')
    rewrite(state, '    run.ok_or(Trap::Malformed { pc: 0 })?(steps, plan, scope)',
            '    run.evaluate(steps, plan, scope)')
    mount = directory / "mount.rs"
    rewrite(mount, '    let evaluator = links.run.ok_or("link the evaluator for a stateful plan")?;',
            '''    let run = port::RunProvider::new(links.run, links.body);
    let evaluator = match run.select(2) {
        Ok(Some(callback)) => callback,
        Err(9) => return Err("link the evaluator for a stateful plan".into()),
        _ => panic!("invalid boot evaluator"),
    };''')
    rewrite(mount, '        run: Some(evaluator),', '        run,')
    rewrite(directory / "hooks.rs", '        let run = links.run;',
            '        let run = port::RunProvider::new(links.run, links.body).select(0).unwrap();')
    rewrite(directory / "guards.rs", 'let Some(run) = state.run else {',
            'let Some(run) = state.run.select(0).unwrap() else {')
    rewrite(directory / "data.rs", 'state.run.ok_or(Trap::Malformed { pc: 0 })?,',
            '''match state.run.select(1) {
            Ok(Some(callback)) => callback,
            Err(8) => return Err(Trap::Malformed { pc: 0 }),
            _ => panic!("invalid data evaluator"),
        },''')
    rewrite(directory / "settlement.rs", 'let run = state.run.ok_or(CoreFault::InvalidPlan)?;',
            '''let run = match state.run.select(3) {
                            Ok(Some(callback)) => callback,
                            Err(10) => return Err(CoreFault::InvalidPlan),
                            _ => panic!("invalid page evaluator"),
                        };''')
    timers = directory / "timers.rs"
    rewrite(timers, "state.run.is_some()", "state.run.select(4).is_ok()", 2)
    rewrite(timers, "let run = state.run.unwrap();", "let run = state.run.select(4).unwrap().unwrap();")
    rewrite(directory / "settlement.rs", """        if let Some(hook) = &state.action_hook {
            hook.borrow_mut().commit_concluded(result.is_err());
        }""", "        port::conclude_hook(state, result.is_err());")
    actions = directory / "actions.rs"
    assert "#[test]" not in actions.read_text()
    shutil.copyfile(Path(__file__).with_name("invoke.rs"), actions)
