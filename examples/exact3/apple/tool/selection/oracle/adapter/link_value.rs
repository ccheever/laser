impl From<[u32;11]> for RequiredLinks {
    fn from(answer:[u32;11])->Self {
        let unit = |code| [None, Some(())][code as usize];
        RequiredLinks {
            requests: [None, Some(RequestFlag(false)), Some(RequestFlag(true))][answer[0] as usize],
            transport: unit(answer[1]),
            router: unit(answer[2]),
            settings: unit(answer[3]),
            lists: [None, Some(ListFlag(false)), Some(ListFlag(true))][answer[4] as usize],
            canvas: unit(answer[5]),
            format: unit(answer[6]),
            geometry: unit(answer[7]),
            surface_answer: unit(answer[8]),
            keyframes: unit(answer[9]),
            components: unit(answer[10]),
        }
    }
}

// The public query still has a BTreeSet return type. Internal callers
// borrow the dense node IDs directly from K's completed walk.
fn at_selection_ids(plan: &exact_plan::Plan) -> Vec<u32> {
    let sites = at_views::sites(plan);
    let roots = svg_roots(plan);
    let (parents, boundaries) = at_views::vector_edges(plan);
    let mut walked = vec![0; parents.len()];
    let mut marked = vec![0; parents.len()];
    let mut stack = vec![0; sites.len()];
    loop {
        match crate::at_bridge::at_selection_vector_ids(&sites, &roots, &parents, &boundaries,
                &mut stack, &mut walked, &mut marked).expect("K vector sites") {
            -1 => stack.resize(at_views::larger(stack.len()), 0),
            n if n >= 0 => {
                stack.truncate(n as usize);
                return stack;
            }
            _ => panic!("invalid vector inputs"),
        }
    }
}
