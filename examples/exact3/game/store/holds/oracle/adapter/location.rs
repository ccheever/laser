
// GsAt describes the one-byte file reference in the K template. Real
// paths and names stay borrowed at their native length through delivery.
fn location(at: At) -> crate::k::GsAt {
    crate::k::GsAt {
        file: crate::k::GsSpan { first: 0, count: 1 },
        line: at.line(),
        column: at.column(),
    }
}
