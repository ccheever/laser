// Each arm compares the shipping method with the corresponding adapter
// entry, first as built, then with the K answer changed after the call.
// The negative binaries each discard one such answer for the stock one.
fn plan() -> Plan {
    Plan {
        nodes: std::array::from_fn(|j| Node {
            parent:j, node_type:1, arm:0, handlers:Ids{len:1}, bindings:Ids{len:0}
        }),
        handlers: std::array::from_fn(|_| Handler {event:Input}),
        router:None,
        facts:Facts{route_arms:None,development:false,tx_split:false},
        doc:1, multiple:false, bits:[19,0], attrs:[0;2], name:["range",""],
        fields:[(0,())].into_iter().collect(), frozen:"", dataset:false, code:vec![]
    }
}
fn page() -> Page {
    Page {
        control_hooks:Some(hot(513)), activation:"<script>x".into(), rebind_controls:false,
        region_edits:vec![], activation_view:None,
    }
}
fn run() {
    let h=hot(517);
    let p=plan();
    let row=RowHooks {control_drop:true,..Default::default()};
    macro_rules! probe {
        ($id:literal, $stock:expr, $adapter:expr) => {{
            let expected=$stock;
            for inject in [false,true] {
                HIT.store(false,Ordering::SeqCst);
                INJECT.store(inject,Ordering::SeqCst);
                let actual=$adapter;
                INJECT.store(false,Ordering::SeqCst);
                assert!(HIT.load(Ordering::SeqCst),"no K return for {}",$id);
                // Compile one binary per entry. Keep the call and its effects.
                let value=if cfg!(bypass=$id) { $stock } else {actual};
                if inject {
                    assert_ne!(value,expected,"ignored K return for {}",$id);
                } else {
                    assert_eq!(value,expected,"stock mismatch for {}",$id);
                }
            }
            println!("checked {}",$id);
        }};
    }
    probe!("textarea_markup",{let mut v=String::new();textarea_markup(&mut v,Some("x"));v},
                              {let mut v=String::new();via_textarea_markup(&mut v,Some("x"));v});
    probe!("drain_button",drain_button("b","a"),via_drain_button("b","a"));
    probe!("cold_doors",{let mut v="page".into();cold_doors(&mut v,cold(0),&[],false,false);v},
                        {let mut v="page".into();via_cold_doors(&mut v,cold(0),&[],false,false);v});
    probe!("actions",cold(2).actions(),cold(2).via_actions());
    probe!("ordered",cold(10).ordered(),cold(10).via_ordered());
    probe!("cold_activation",cold(2).activation(),cold(2).via_activation());
    probe!("bind_action",cold(2).bind_action(&p,false),cold(2).via_bind_action(&p,false));
    probe!("retain_focus",retain_focus(&p),via_retain_focus(&p));
    probe!("row_kind",row_kind(&p,0,&p.nodes[0]),via_row_kind(&p,0,&p.nodes[0]));
    probe!("readonly",readonly(&p,0,&p.nodes[0]),via_readonly(&p,0,&p.nodes[0]));
    probe!("for_plan",Hooks::for_plan(&p,&p,false,false).bits(),Hooks::via_for_plan(&p,&p,false,false).bits());
    probe!("boot_turn",{let mut v=String::new();h.boot_turn(&mut v,true,false,true);v},
                       {let mut v=String::new();h.via_boot_turn(&mut v,true,false,true);v});
    probe!("finish_adoption",{let mut v=String::new();h.finish_adoption(&mut v,true,"truee");v},
                             {let mut v=String::new();h.via_finish_adoption(&mut v,true,"truee");v});
    probe!("event_dispatch",h.event_dispatch(),h.via_event_dispatch());
    probe!("activates_early",h.activates_early(),h.via_activates_early());
    probe!("restores_at_startup",h.restores_at_startup(),h.via_restores_at_startup());
    probe!("activation",h.activation(),h.via_activation());
    probe!("activation_body",h.activation_body(false),h.via_activation_body(false));
    probe!("retire",h.retire(),h.via_retire());
    probe!("bootstrap",h.bootstrap(true,true),h.via_bootstrap(true,true));
    probe!("rows",h.rows("x;",true).ordered,h.via_rows("x;",true).ordered);
    probe!("activate",{let mut q=page();activate(&p,&mut q).unwrap();q.activation},
                      {let mut q=page();via_activate(&p,&mut q).unwrap();q.activation});
    probe!("owned",emission::owned("x.value"),via::owned("x.value"));
    probe!("routed_payload",emission::routed_payload(7,"x"),via::routed_payload(7,"x"));
    probe!("placement",row.placement(),row.via_placement());
    probe!("drop_child",row.drop_child(),row.via_drop_child());
    probe!("remove",row.remove(),row.via_remove());
    probe!("runtime",row.runtime("x","y","z"),row.via_runtime("x","y","z"));
    probe!("parts",parts("/*control.x*/",&[("x","v")]),via::parts("/*control.x*/",&[("x","v")]));
    probe!("error",parts("",&[("x","")]).unwrap_err(),via::parts("",&[("x","")]).unwrap_err());
    probe!("literal",emission::ROW_PLACEMENT,via::literal(0,false));
    probe!("default",RowHooks::default().row_input,via::defaults().row_input);
    via::limits();
}
fn main(){run()}
