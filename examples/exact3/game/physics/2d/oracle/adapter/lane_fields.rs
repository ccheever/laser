impl Pack {
    pub(super) fn pass_row(&self,i:usize)->k::P2PassRow {
        let p=self;
        k::P2PassRow {
            a:p.ends[0][i], b:p.ends[1][i], count:1+u32::from(p.two[i]!=0),
            joint:0,swept:p.swept[i],custom:1,nx:p.nx.0[i],ny:p.ny.0[i],
            nax:p.n_arm[0][0].0[i],nay:p.n_arm[0][1].0[i],nbx:p.n_arm[1][0].0[i],nby:p.n_arm[1][1].0[i],
            ndx:p.n_diag[0].0[i],ndy:p.n_diag[1].0[i],noff:p.n_off.0[i],
            tax:p.t_arm[0][0].0[i],tay:p.t_arm[0][1].0[i],tbx:p.t_arm[1][0].0[i],tby:p.t_arm[1][1].0[i],
            tdx:p.t_diag[0].0[i],tdy:p.t_diag[1].0[i],toff:p.t_off.0[i],
            mu:p.mu.0[i],depth:p.depth.0[i],scale:p.mass_scale.0[i],decay:p.impulse_scale.0[i],bias:p.bias_rate.0[i],
            gx:p.gap[0].0[i],gy:p.gap[1].0[i],jx:p.j[0].0[i],jy:p.j[1].0[i],tx:p.t[0].0[i],ty:p.t[1].0[i],
            first:p.responded[0][i],second:p.responded[1][i],arm:0.,spent:0.
        }
    }
    pub(super) fn store_lane(&mut self,i:usize,v:&[u32]) {
        for j in 0..2 {
            self.j[j].0[i]=f32::from_bits(v[j]);
            self.t[j].0[i]=f32::from_bits(v[j+2]);
            self.responded[j][i]=v[j+4].wrapping_neg();
        }
    }
}
