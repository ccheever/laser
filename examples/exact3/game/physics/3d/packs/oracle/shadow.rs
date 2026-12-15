pub(crate) fn probe_shadow(r:&Row,rp:&RowPoints,b:&[Body],threshold:f32,w:&mut Vec<u32>){
    let support=core::array::from_fn(|p|Row::support_gap(rp,p));
    let masses=r.ids.map(|id|b[id].mass.inv_mass);
    w.extend([same(-0.),same(f32::from_bits(0xffc12345)),same(-1.)]);
    w.extend(bits(r,rp,(support,masses,reach(r,rp)),threshold));
}
