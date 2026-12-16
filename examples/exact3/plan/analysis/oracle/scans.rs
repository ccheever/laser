use super::*;
use a::row_deps::*;
use exact_plan::*;
use wire::pack;
pub fn code(p: &mut Plan, s: &[u8]) -> Code {
    let c = Code {
        offset: u32::try_from(p.code.len()).unwrap(),
        len: u32::try_from(s.len()).unwrap(),
    };
    p.code.to_mut().extend(s);
    c
}
pub fn node(arm: Option<ArmsId>) -> NodesRow {
    NodesRow {
        node_type: 0,
        parent: None,
        arm,
        order: 0,
        handlers: Default::default(),
        bindings: Default::default(),
        surface: None,
    }
}
pub fn action(body: Code) -> ActionsRow {
    ActionsRow {
        name: StrId(0),
        params: Default::default(),
        writes: Default::default(),
        body,
    }
}
pub fn derive(body: Code, unsettled: bool) -> DerivesRow {
    DerivesRow {
        name: StrId(0),
        ty: TypesId(0),
        owner: None,
        unsettled,
        body,
    }
}
fn trace(r: RowDependencies) -> Vec<u8> {
    let mut b = r.outer_frames.to_le_bytes().to_vec();
    b.push(r.opaque as u8);
    for input in r.inputs {
        let (tag, x) = match input {
            Input::Slot(x) => (0, x),
            Input::Derive(x) => (1, x),
            Input::Resource(x) => (2, x),
            Input::PendingResource(x) => (3, x),
            Input::PendingMutation(x) => (4, x),
            Input::FailedResource(x) => (5, x),
            Input::Clock => (6, 0),
        };
        b.push(tag);
        b.extend(u32::try_from(x).unwrap().to_le_bytes())
    }
    b
}
pub fn harvest() {
    let mut f = Cases::new("scans");
    let mut p = Plan::default();
    f.case(0, pack(&p, !0), [a::press_writes_router(&p) as u8]);
    p.nodes.to_mut().push(node(None));
    p.writes.push(WritesRow { slot: SlotsId(3) });
    p.actions.push(action(Code::default()));
    p.actions.push(ActionsRow {
        writes: WritesRange { start: 0, len: 1 },
        ..action(Code::default())
    });
    for i in [0, 1] {
        p.handlers.push(HandlersRow {
            event: EventKind::Press,
            action: ActionsId(i),
            args: Default::default(),
        });
    }
    for (start, len) in [(0, 0), (0, 2), (1, 1)] {
        p.nodes.to_mut()[0].handlers = HandlersRange { start, len };
        for r in [None, Some(SlotsId(3)), Some(SlotsId(7))] {
            p.router = r;
            f.case(
                4,
                pack(&p, 0),
                [a::press_writes_router_at(&p, NodesId(0)).map_or(2, u8::from)],
            );
            f.case(0, pack(&p, !0), [a::press_writes_router(&p) as u8]);
        }
    }
    p.writes[0].slot = SlotsId(u32::MAX);
    p.router = None;
    f.case(0, pack(&p, !0), [a::press_writes_router(&p) as u8]);
    p.tools.push(ToolsRow {
        name: StrId(0),
        consequence: StrId(0),
        additive: false,
        idempotent: false,
        closed: false,
        description: StrId(0),
        action: ActionsId(0),
        returns: None,
        fails: None,
        available: None,
        face: StrId(0),
    });
    let send = code(&mut p, &[41, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 40]);
    p.derives.push(derive(send, true));
    for body in [
        vec![41],
        vec![255],
        vec![7, 0, 0, 0, 0, 40],
        vec![1, 41, 40],
    ] {
        p.actions[0].body = code(&mut p, &body);
        f.case(1, pack(&p, 0), [a::tools::sends(&p, 0) as u8]);
    }
    for body in [
        vec![7, 1, 0, 0, 0, 40],
        vec![7, 0, 0, 0, 0, 39],
        vec![7, 0, 0, 0, 0, 40, 40],
    ] {
        p.actions[0].body = code(&mut p, &body);
        f.case(1, pack(&p, 0), [a::tools::sends(&p, 0) as u8]);
    }
    p.derives[0].unsettled = false;
    p.actions[0].body = code(&mut p, &[7, 0, 0, 0, 0, 40]);
    f.case(1, pack(&p, 0), [a::tools::sends(&p, 0) as u8]);
    p.derives[0].unsettled = true;
    for id in 0..64 {
        let c = code(&mut p, &[7, id, 0, 0, 0, 40]);
        p.derives.push(derive(c, true));
        if id >= 62 {
            p.actions[0].body = c;
            f.case(1, pack(&p, 0), [a::tools::sends(&p, 0) as u8]);
        }
    }
    let mut p = Plan::default();
    p.arms.push(ArmsRow {
        region: RegionsId(0),
    });
    p.nodes.to_mut().push(node(Some(ArmsId(0))));
    p.nodes.to_mut().push(NodesRow {
        parent: Some(NodesId(0)),
        ..node(None)
    });
    p.regions.push(RegionsRow {
        kind: RegionKind::Each,
        parent: None,
        arm: None,
        order: 0,
        subject: Code::default(),
        key: Code::default(),
        arms: ArmsRange { start: 0, len: 1 },
    });
    for c in [
        &[14, 1, 0, 0, 0, 40][..],
        &[14, 2, 0, 0, 0, 40],
        &[33, 15, 40],
        &[6, 1, 0, 0, 0, 40],
        &[33, 14, 40],
        &[6, 15, 0, 0, 0, 40],
        &[255],
    ] {
        p.regions[0].subject = code(&mut p, c);
        f.case(2, pack(&p, 1), [a::rows::repeated(&p, NodesId(1)) as u8])
    }
    p.regions[0].kind = RegionKind::Match;
    f.case(2, pack(&p, 0), [a::rows::repeated(&p, NodesId(0)) as u8]);
    let inner = code(&mut p, &[6, 2, 0, 0, 0, 40]);
    p.derives
        .extend([derive(inner, true), derive(inner, false)]);
    p.bindings.to_mut().push(BindingsRow {
        expr: inner,
        kind: BindingKind::Prop,
        id: 0,
        written: false,
    });
    p.nodes.to_mut()[1].bindings = BindingsRange { start: 0, len: 1 };
    let subject = code(&mut p, &[7, 0, 0, 0, 0, 7, 1, 0, 0, 0, 40]);
    p.arms.push(ArmsRow {
        region: RegionsId(1),
    });
    p.regions.push(RegionsRow {
        arm: Some(ArmsId(0)),
        subject,
        arms: ArmsRange { start: 1, len: 1 },
        ..p.regions[0].clone()
    });
    let arg = code(&mut p, &[47, 4, 0, 40]);
    p.nodes.to_mut().push(NodesRow {
        surface: Some(SurfacesId(0)),
        ..node(Some(ArmsId(1)))
    });
    p.surfaces.push(SurfacesRow {
        mode: SurfaceArgsMode::Named,
        name: StrId(0),
        args: SurfaceArgsRange { start: 0, len: 1 },
    });
    p.surface_args.push(SurfaceArgsRow {
        name: StrId(0),
        expr: arg,
    });
    p.regions[1].kind = RegionKind::When;
    p.nodes.to_mut().push(NodesRow {
        bindings: BindingsRange { start: 1, len: 1 },
        ..node(None)
    });
    let expr = code(&mut p, &[6, 99, 0, 0, 0, 40]);
    p.bindings.to_mut().push(BindingsRow {
        expr,
        kind: BindingKind::Prop,
        id: 0,
        written: false,
    });
    for op in [44, 51, 52] {
        let b = [op, 5, 0, 0, 0, op, 6, 0, 0, 0, 40];
        p.bindings.to_mut()[0].expr = code(&mut p, &b);
        f.case(3, pack(&p, 0), trace(row_dependencies(&p, RegionsId(0))));
    }
    p.regions[1].kind = RegionKind::Match;
    f.case(3, pack(&p, 0), trace(row_dependencies(&p, RegionsId(0))));
    for x in random().take(16).chain([0, 1, 63, 255]) {
        let mut b = vec![33, 0, 10, x as u8, 0, 11, 1, 0];
        for op in [43, 45, 50, 53, 8, 44, 51, 52, 6] {
            b.push(op);
            b.extend(x.to_le_bytes())
        }
        b.push(40);
        if x % 3 == 1 {
            b.push(255)
        }
        if x % 3 == 2 {
            b.extend([59, 0, 0, 0, 0])
        }
        p.bindings.to_mut()[0].expr = code(&mut p, &b);
        f.case(3, pack(&p, 0), trace(row_dependencies(&p, RegionsId(0))));
    }
    // Two inputs need both sorting and deduplication, even without a third.
    for (slots, expected) in [
        (&[][..], vec![]),
        (&[7][..], vec![Input::Slot(7)]),
        (&[1, 0][..], vec![Input::Slot(0), Input::Slot(1)]),
        (&[3, 3][..], vec![Input::Slot(3)]),
        (&[2, 1, 0][..], vec![Input::Slot(0), Input::Slot(1), Input::Slot(2)]),
    ] {
        let mut p = Plan::default();
        p.arms.push(ArmsRow { region: RegionsId(0) });
        p.regions.push(RegionsRow {
            kind: RegionKind::Each, parent: None, arm: None, order: 0,
            subject: Code::default(), key: Code::default(),
            arms: ArmsRange { start: 0, len: 1 },
        });
        p.nodes.to_mut().push(NodesRow {
            bindings: BindingsRange { start: 0, len: 1 },
            ..node(Some(ArmsId(0)))
        });
        let mut bytes = vec![];
        for &slot in slots {
            bytes.extend([6, slot, 0, 0, 0]);
        }
        bytes.push(40);
        let expr = code(&mut p, &bytes);
        p.bindings.to_mut().push(BindingsRow {
            expr, kind: BindingKind::Prop, id: 0, written: false,
        });
        let deps = row_dependencies(&p, RegionsId(0));
        assert_eq!(deps.inputs, expected);
        f.case(3, pack(&p, 0), trace(deps));
    }
    for depth in [62, 63, 64, 65] {
        let mut p = Plan::default();
        for i in 0..=depth {
            p.arms.push(ArmsRow { region: RegionsId(i) });
            p.regions.push(RegionsRow {
                kind: RegionKind::Each, parent: None,
                arm: if i == 0 { None } else { Some(ArmsId(i-1)) },
                order: 0, subject: Code::default(), key: Code::default(),
                arms: ArmsRange { start: i, len: 1 },
            });
        }
        p.nodes.to_mut().push(NodesRow {
            bindings: BindingsRange { start:0, len:1 },
            ..node(Some(ArmsId(depth)))
        });
        for index in [1, 2, 62, 63, 64] {
            let expr = code(&mut p, &[10,index,0,40]);
            p.bindings.to_mut().clear();
            p.bindings.to_mut().push(BindingsRow {expr,kind:BindingKind::Prop,id:0,written:false});
            f.case(3,pack(&p,0),trace(row_dependencies(&p,RegionsId(0))));
        }
    }
}
