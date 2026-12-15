"""Rust owns the actual reference, the page address and the watch hooks."""


def install(src, stock, replace, body):
    text = (stock/'guard.rs').read_text()
    before, rest = text.split('impl<C> Deref for Mut')
    call = 'crate::k::gs_guard_action({}, !self.written.is_null(), self.hold).unwrap()'
    rest = rest.replace('if self.written.is_null() {', 'if '+call.format(0)+' == 1 {', 1)
    rest = rest.replace('if self.written.is_null() {', 'if '+call.format(1)+' == 2 {', 1)
    rest = rest.replace('if self.hold != COVERED {', 'if '+call.format(2)+' == 3 {')
    (src/'guard.rs').write_text(before+'impl<C> Deref for Mut'+rest)
