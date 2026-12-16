#[test]
fn cp_data_vectors_redirect() {
    let bytes = |s: &str| if s.is_empty() { "-".to_owned() } else {
        s.as_bytes().iter().map(|x| format!("{x:02x}")).collect::<String>()
    };
    for target in ["/", "/login", "/x?lang=fr", "/login?next=old", "/next=/x"] {
        for accepts in [false,true] {
            let mut b = exact_plan::builder::PlanBuilder::default();
            b.route("login",target,None,true,false);
            if accepts { b.query_param("next"); }
            for current in ["home","login"] {
                for (orig,fragment) in [("/p/1",""),("/p/1","test"),("/p#abc","x"),
                    ("/?é=a+b%20","!~*'() 😀"), ("",""),("azAZ09-_.", "a#b")] {
                    let answer = guard_redirect_url(b.plan(),current,orig,fragment,0);
                    println!("VECTOR url {} {} {} {} {} {}",bytes(target),u32::from(current=="login"),
                        u32::from(accepts),bytes(orig),bytes(fragment),bytes(&answer));
                }
            }
        }
    }
}
