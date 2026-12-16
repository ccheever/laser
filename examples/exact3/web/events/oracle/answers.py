"""Inject a wrong result *after* a successful call on a direct-test thread."""
import re


def instrument(bindings):
    edits = {
        'web_events_row': 'out_ret.dom = u32::from(out_ret.dom == 0);',
        'web_events_view_flags': 'out_ret ^= 1 | 16 | 64;',
        'web_events_control': 'out_ret ^= 1;',
        'web_focus_result': 'out_ret ^= 1;',
        'web_events_ink_view': 'out_ret = i64::from(out_ret == 0);',
        'web_commands_walk': 'if out_ret >= 0 { out_ret = i64::from(out_ret == 0); }',
        'web_events_policy': 'if tooltip != 0 && out_ret == 0 { dst[0]=b\'!\'; out_ret=1; }',
    }

    def inject(m):
        body, name, params, ty = m[0], m[1], m[2], m[3]
        change = edits.get(name)
        if ty == 'bool':
            change = 'out_ret = !out_ret;'
        elif change is None and 'dst: &mut [u8]' in params and ty == 'i64':
            # A valid, different byte even for the empty runtime.
            change = """if out_ret >= 0 && !dst.is_empty() {
                dst[0] = if out_ret == 0 || dst[0] != b'!' { b'!' } else { b'?' };
                if out_ret == 0 { out_ret = 1; }
            }"""
        if not change:
            return body
        assert body.count('Ok(out_ret)') == 1, name
        return body.replace('Ok(out_ret)', 'if crate::alter_answer("'+name+'") { '+change+' }\n    Ok(out_ret)')

    return re.sub(r'(?ms)^pub fn (web_\w+)\(([^\n]*)\) -> Result<(\w+), LaserError> \{.*?^\}', inject, bindings)
