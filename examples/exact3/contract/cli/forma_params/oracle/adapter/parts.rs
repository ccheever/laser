        let place=positions.len().try_into().unwrap();
        positions.push(site);
        let mut parts=Vec::new();
        for binding in site["bindings"].as_array().into_iter().flatten(){
            let name=packet.string(binding["row"].as_str().unwrap_or(""));
            for state in binding["states"].as_array().into_iter().flatten(){
                let k=match state["state"].as_str(){Some("active")=>3,Some("hover")=>1,Some("focus-visible")=>2,_=>0};
                let at=state.get("at").map_or(u32::MAX,|v| {
                    let id=positions.len().try_into().unwrap();
                    positions.push(v);
                    id
                });
                parts.push(packet.tuple(&[name,k,at]));
            }
        }
        let parts=packet.list(&parts);
