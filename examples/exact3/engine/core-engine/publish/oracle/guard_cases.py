"""Exercise the actual cfg-gated expressions even without the drawing product."""
import re

def probes(source):
    take,=re.findall(r'if (.+?) \{\n            return Ok\(None\);',source[source.index('fn take_whole_revision'):source.index('fn finish_native_delta')])
    effects=re.findall(r'None if (.+?) => self.view.scene.effect_revision',source)
    delta=re.search(r'let based\s*=\s*([^\n]+);',source[source.index('fn walk_native'):]).group(1)
    assert len(effects)==2
    def local(expr):
        for before,after in [('self.session.is_none()','!opened'),('self.session.is_some()','opened'),
              ('self.view.status.in_flight()','flight'),('self.has_resolved_dialog_commands()','resolved'),
              ('self.view.last.is_some()','last')]:
            expr=expr.replace(before,after)
        return expr
    return '''
#[test]
fn native_and_drawing_guards(){
    for mask in 0..4 {
        let opened=mask&1!=0;
        let flight=mask&2!=0;
        let (allowed,last,resolved)=(opened,flight,flight);
        assert_eq!((TAKE), !opened || flight);
        assert_eq!((DELTA), allowed && last);
        assert_eq!((EFFECT1), resolved);
        assert_eq!((EFFECT2), resolved);
    }
}
'''.replace('TAKE',local(take)).replace('DELTA',local(delta)).replace('EFFECT1',local(effects[0])).replace('EFFECT2',local(effects[1]))
