from . import replace,patch,Path
from overlay import add

def solver(src):
    replace(src,'solver','wide_bytes','k::p2_wide_bytes(rows.try_into().unwrap(),bodies.try_into().unwrap()).unwrap()')
    replace(src,'solver','resist','''let [a,z]=row.ids;
        let r=k::p2_resist(self.arm,self.spent,row.j.x,row.j.y,b[a].spin,b[z].spin,
            b[a].mass.inv_inertia,b[z].mass.inv_inertia).unwrap();
        self.spent=r.spent; b[a].spin=r.first; b[z].spin=r.second;''')
    def row(name,body):replace(src,'solver/row',name,body)
    add(src/'solver/row.rs',Path(__file__).with_name('row.rs').read_text())
    row('new','''unpack(k::p2_axis(k::v(arm[0]),k::v(arm[1]),a.mass.inv_mass,b.mass.inv_mass,
        a.mass.inv_inertia,b.mass.inv_inertia).unwrap())''')
    row('speed','k::unpack(k::p2_speed(&pack(*self),&k::endpoint(a),&k::endpoint(b),k::v(n)).unwrap())')
    row('product','k::unpack(k::p2_product(&pack(*self),k::v(j)).unwrap())')
    row('normal','k::unpack(k::p2_normal(k::v(self.diag),self.off,k::v(rhs),k::v(old),enabled[0],enabled[1],joint).unwrap())')
    row('refresh_contact_axes','''let [[a,b],[c,d]]=anchors;
        let r=k::p2_refresh(k::v(a),k::v(b),k::v(c),k::v(d),k::v(vec2(disc_radius)),
            k::v(pa),k::v(rota),k::v(pz),k::v(rotz),k::v(n),k::v(t),im_sum,iia,iiz,count>1,swept,thin,slop,
            start,*touching,closing_gap[0],closing_gap[1],false,0.).unwrap();
        *touching=r.touching;
        (k::unpack(r.gap),k::unpack(r.geom),unpack(r.normal),unpack(r.tangent))''')
    row('capture_point_2d','''let r=k::p2_capture(vn,gap,swept_rest,h,threshold,*approach,*responded).unwrap();
        *closing=r.closing; *approach=r.approach; *responded=r.responded; r.bounce''')
    row('bounce_point_2d','''let state=|v:BodyVel,b:&Body|k::P2BodyVel{v:k::v(v.v),spin:v.spin,..k::endpoint(b)};
        let r=k::p2_bounce(k::v(ba.p),k::v(bz.p),&state(*va,ba),&state(*vz,bz),
            k::v(n),k::v(vec2(arm)),k_diag,rest,approach,geom_gap).unwrap();
        for (dst,v) in [(va,r.pair.a),(vz,r.pair.b)] { dst.v=k::unpack(v.v); dst.spin=v.spin; }
        r.accepted''')
    row('apply','''let [a,z]=self.ids.map(|i|k::endpoint(&b[i]));
        let [na,nb]=self.normal.arm.map(k::v);
        let [ta,tb]=self.tangent.arm.map(k::v);
        let pair=k::p2_apply(&a,&z,k::v(self.n),na,nb,ta,tb,k::v(j),k::v(t)).unwrap();
        k::velocities(b,self.ids,pair);''')
    row('width','k::p2_width(self.count.try_into().unwrap(),self.joint.is_some()).unwrap()')
    row('bears_load','''k::p2_bears_load(self.swept,self.joint.is_some(),self.count.try_into().unwrap(),
        k::v(self.j),k::v(self.geometric_gap),self.depth).unwrap()''')
    row('refresh','transition(self,b,0,k::P2Config{slop,..Default::default()},start);')
    row('capture','transition(self,b,1,k::P2Config{h,threshold,..Default::default()},false);')
    for method,op,config in [('warm',2,'k::P2Config::default()'),('solve_inner',3,'k::settings(c,h,relax)'),
                             ('bounce',4,'k::settings(c,0.,false)')]:
        row(method,f'''let pair=transition(self,b,{op},{config},false);
        k::velocities(b,self.ids,pair);''')
