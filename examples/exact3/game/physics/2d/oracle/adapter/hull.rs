fn descriptor(h:&Hull)->k::P2Hull {
    let [prev,next]=h.ghosts.unwrap_or_default();
    k::P2Hull{
        radius:h.radius,
        boxed:h.axis.is_some(),axis:k::v(h.axis.unwrap_or_default()),
        segment:h.ghosts.is_some(),prev:k::v(prev),next:k::v(next),
        first:h.exposed[0],last:h.exposed[1],
    }
}
fn unpack_patch(p:k::P2Patch)->Patch{
    let witness=|w:k::P2Witness|Witness{
        a:k::unpack(w.a),b:k::unpack(w.b),
        feature:[w.x.feature,w.y.feature],
        core:[k::unpack(w.x.core),k::unpack(w.y.core)],
        reach:[k::unpack(w.x.reach),k::unpack(w.y.reach)],
    };
    Patch{
        n:k::unpack(p.n),
        points:[witness(p.first),witness(p.second)],
        count:p.count as usize,
        lower_bound:p.bounded.then_some(p.lower),
    }
}
