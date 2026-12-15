fn read_rect(d: &[u32]) -> LayoutRect {
    LayoutRect {
        x: u(d[0]),
        y: u(d[1]),
        width: u(d[2]),
        height: u(d[3]),
    }
}
fn read_sides(d: &[u32]) -> LayoutSides {
    LayoutSides {
        top: u(d[0]),
        right: u(d[1]),
        bottom: u(d[2]),
        left: u(d[3]),
    }
}
fn read_proof(code: u32) -> HeightProof {
    match code {
        0 => HeightProof::Definite,
        1 => HeightProof::Measured,
        2 => HeightProof::Unproved,
        _ => unreachable!(),
    }
}
