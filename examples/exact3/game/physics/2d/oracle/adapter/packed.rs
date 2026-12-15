    let mut ends=Ends::load(&pack.ends,vels);
    let (c,h)=settings;
    for i in 0..pack.len as usize {
        let v=|x:F,y:F|k::GMV2{x:x.0[i],y:y.0[i]};
        let fields=|x:[F;2]|v(x[0],x[1]);
        let axis=|arms:[[F;2];2],diag:[F;2],off:F|k::P2Axis{
            a:fields(arms[0]),b:fields(arms[1]),diag:fields(diag),off:off.0[i]
        };
        let endpoint=|e:usize|k::P2BodyVel{v:v(ends.vx[e],ends.vy[e]),spin:ends.spin[e].0[i],
            mass:pack.inv_mass[e].0[i],inertia:pack.inv_inertia[e].0[i]};
        let coeff=k::PcSoftCoeffs{mass_scale:pack.mass_scale.0[i],impulse_scale:pack.impulse_scale.0[i],
            bias_rate:pack.bias_rate.0[i]};
        let row=k::P2Row{n:v(pack.nx,pack.ny),normal:axis(pack.n_arm,pack.n_diag,pack.n_off),
            tangent:axis(pack.t_arm,pack.t_diag,pack.t_off),mu:pack.mu.0[i],depth:pack.depth.0[i],coeff,
            gap:fields(pack.gap),two:pack.two[i]!=0,joint:false,swept:pack.swept[i]!=0};
        let old=k::P2Impulses{j:fields(pack.j),t:fields(pack.t),first:pack.responded[0][i]!=0,second:pack.responded[1][i]!=0};
        let solved=k::p2_lane(&row,&k::settings(*c,h,relax),&old,&endpoint(0),&endpoint(1),pack.active[i]!=0,SEED).unwrap();
        let s=solved.impulses;
        pack.j[0].0[i]=s.j.x;
        pack.j[1].0[i]=s.j.y;
        pack.t[0].0[i]=s.t.x;
        pack.t[1].0[i]=s.t.y;
        pack.responded[0][i]=u32::from(s.first).wrapping_neg();
        pack.responded[1][i]=u32::from(s.second).wrapping_neg();
        for (e,b) in [solved.pair.a,solved.pair.b].into_iter().enumerate(){
            ends.vx[e].0[i]=b.v.x;
            ends.vy[e].0[i]=b.v.y;
            ends.spin[e].0[i]=b.spin;
        }
    }
    ends.store(&pack.ends,pack.len as usize,vels);
