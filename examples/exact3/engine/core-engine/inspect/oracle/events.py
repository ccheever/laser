"""Re-use the generated event layout and the original native match in the oracle only."""
def events(source,scene):
    start=scene.index('pub enum NativeEvent {')
    layout=scene[start:scene.index('}',start)+1]
    start=source.index('match kind {',source.index('fn dev_aim_input('))
    match=source[start:source.index('\n                },',start)+18]
    names=[line.split('=')[0].strip() for line in layout.splitlines() if '=' in line]
    return ('mod exact_scene {'+layout+'}\nuse exact_plan::EventKind;\n'
            'fn aim(kind:exact_scene::NativeEvent)->Option<EventKind>{Some('+match+')}\n'
            'fn events(){for kind in ['+','.join('exact_scene::NativeEvent::'+n for n in names)+']'
            '.into_iter().enumerate(){println!("event\\t{}\\t{}",kind.0,aim(kind.1).map_or(255,|k|k as u8));}}')
