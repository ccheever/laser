// Read the original private lane state after a single operation.
pub(super) fn probe_kernel(p:&mut Pack,v:&mut [BodyVel],c:&PhysicsConfig,h:f32,relax:bool)->u64 {
    solve::kernel::<true>(p,v,(c,h),relax)
}
pub(super) fn probe_bits(p:&Pack,a:&PackAux,k:usize,w:&mut Vec<u32>){
    w.extend([p.uniform_order as u32,p.four_point_pack() as u32,
        a.bounced as u32,a.has_closing as u32,a.may_bounce as u32,
        a.rows[k],u32::from_le_bytes(p.slot[k]),u32::from_le_bytes(p.order[k]),
        a.max_arm[k][0].to_bits(),a.max_arm[k][1].to_bits(),a.support_slop[k].to_bits(),
        p.bears_load(a,k) as u32]);
    for s in 0..a.counts[k] as usize {
        w.extend([a.raw_gap[k][s].to_bits(),p.gap[s].0[k].to_bits(),
            a.approach[k][s].to_bits(),a.closing_gap[k][s] as u32,p.responded[s][k]]);
    }
}
pub(super) fn probe_masks(p:&Pack,a:&PackAux,w:&mut Vec<u32>) {
    for i in 0..4 {
        w.extend([a.rows[i],a.counts[i] as u32,u32::from_le_bytes(p.slot[i]),
            p.stage[0][i],p.stage[1][i],p.same[0][i],p.same[1][i],p.has[0][i],
            p.has[1][i],p.has[2][i],p.has[3][i],p.swept[i],p.rough[i]]);
    }
}
