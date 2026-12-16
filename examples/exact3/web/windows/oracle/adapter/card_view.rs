use crate::{shared_plan_view as shared, windows_k as kg};
struct Cards {
    view: shared::View,
    sites: Vec<kg::WebWindowsCard>,
    guards: Vec<kg::WebWindowsGuard>,
    styles: u32,
}
impl Cards {
    fn new(plan: &Plan) -> Self {
        let view = shared::view(plan);
        let included = plan
            .nodes
            .iter()
            .map(|n| crate::regions::included(plan, n.parent, n.arm) as u8)
            .collect::<Vec<_>>();
        let keys = [
            PropId::GroupedRowSeparator as u32,
            PropId::ImageSource as u32,
            PropId::AccessibilityElementsHidden as u32,
            PropId::ListStyle as u32,
            RegionKind::When as u32,
        ];
        let mut sites = vec![Default::default(); plan.nodes.len()];
        let mut guards = vec![Default::default(); plan.arms.len()];
        let styles = kg::web_grouped_view(
            &view.nodes,
            &view.regions,
            &view.arms,
            &view.bindings,
            &view.strs,
            &plan.code,
            &view.text,
            &included,
            &keys,
            &mut sites,
            &mut guards,
        )
        .unwrap();
        kg::observed("cards");
        Self {
            view,
            sites,
            guards,
            styles: styles.try_into().unwrap(),
        }
    }
    fn ids(&self) -> impl Iterator<Item = NodesId> + '_ {
        self.sites
            .iter()
            .enumerate()
            .filter(|(_, s)| s.card != 0)
            .map(|(i, _)| NodesId(i as u32))
    }
    fn card(&self, site: usize) -> Option<NodesId> {
        let owner = self.sites[site].owner;
        self.sites
            .get(owner as usize)
            .filter(|s| s.card != 0)
            .map(|_| NodesId(owner))
    }
    fn source(&self, plan: &Plan, i: usize) -> Option<String> {
        let s = self.sites[i];
        if s.source != shared::NONE {
            return Some(plan.str(StrId(s.source)).to_owned());
        }
        if s.image == shared::NONE {
            return None;
        }
        // props::literal also accepts nonliteral expressions that lower
        // to a quoted string. Their evaluation belongs to expr-eval.
        crate::projection::props::literal(plan, i, PropId::ImageSource)
    }
}
fn leading_rows(plan: &Plan, cards: &Cards) -> Vec<NodesId> {
    ordered_sites(
        plan,
        plan.nodes.iter().enumerate().filter_map(|(site, n)| {
            if n.node_type != NodeType::Image as u8
                || !crate::regions::included(plan, n.parent, n.arm)
            {
                return None;
            }
            let source = cards.source(plan, site)?;
            let (owner, kind) = symbol(plan, cards, site, &source)?;
            (kind == "lead").then_some(owner)
        }),
    )
}
