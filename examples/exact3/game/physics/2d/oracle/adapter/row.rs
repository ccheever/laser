fn pack(a:Axis)->k::P2Axis{
    k::P2Axis{a:k::v(a.arm[0]),b:k::v(a.arm[1]),diag:k::v(a.diag),off:a.off}
}
fn unpack(a:k::P2Axis)->Axis{
    Axis{arm:[k::unpack(a.a),k::unpack(a.b)],diag:k::unpack(a.diag),off:a.off}
}
fn input(r:&Row)->k::P2Row{
    let s=r.coeff.unwrap_or(SoftCoeffs::HARD);
    k::P2Row{n:k::v(r.n),normal:pack(r.normal),tangent:pack(r.tangent),mu:r.mu,depth:r.depth,
        coeff:k::PcSoftCoeffs{mass_scale:s.mass_scale,impulse_scale:s.impulse_scale,bias_rate:s.bias_rate},
        gap:k::v(r.gap),two:r.count==2,joint:r.joint.is_some(),swept:r.swept}
}
fn impulses(r:&Row)->k::P2Impulses {
    k::P2Impulses{j:k::v(r.j),t:k::v(r.t),first:r.responded[0],second:r.responded[1]}
}
fn history(r:&Row)->k::P2History {
    k::P2History {gap:k::v(r.gap),rate:k::v(vec2(r.approach)),first:r.responded[0],second:r.responded[1],
        close0:r.closing_gap[0],close1:r.closing_gap[1]}
}
