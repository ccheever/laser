use crate::{emit, head::*, pack::Wire, views};
use exact_kernel_style::{NodeType as N, PropId as P, PropList, PropValue};
use std::cell::RefCell;

struct Row(N, PropList, Vec<u32>);
fn row(n: N, children: &[u32], text: &[(P, &str)]) -> Row {
    let mut p = PropList::new();
    for &(k, v) in text {
        p.set(k, v.into());
    }
    Row(n, p, children.into())
}
fn cases(rows: &[Row], root: &[u32], blocks: &[Option<bool>], at: Option<u32>) {
    let tape = RefCell::new(views::begin(root));
    let node = |id: u32| {
        let n = rows
            .get(id as usize)
            .map(|r| (r.0, &r.1, Children::ids(&r.2)));
        views::node(&mut tape.borrow_mut(), id, n.as_ref());
        n
    };
    let h = head_of(root.to_vec(), node);
    let mut expected = Wire::default();
    for (_, v) in h.fields() {
        expected.optional(v);
    }
    expected.words(&[h.status.map_or(u32::MAX, u32::from), h.edited.into()]);
    emit("head", &tape.borrow().0, 0, &expected.0);
    *tape.borrow_mut() = views::begin(root);
    let tabs = tab_panels(&node, &Children::owned(root.to_vec()));
    emit(
        "tabs",
        &tape.borrow().0,
        tabs.len() as u64,
        &tabs
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    if let Some(id) = at {
        for covered in [false, true] {
            *tape.borrow_mut() = views::begin(&[id]);
            let parent = |i| {
                let x = rows.iter().position(|r| r.2.contains(&i)).map(|k| k as u32);
                views::reply(&mut tape.borrow_mut(), 2, i, x);
                x
            };
            let block = |i| {
                let x = blocks.get(i as usize).copied().flatten();
                views::reply(&mut tape.borrow_mut(), 3, i, x.map(u32::from));
                x
            };
            let result = if covered {
                crate::covered::covered(id, node, parent, block)
            } else {
                inactive_of(id, node, parent, block)
            };
            emit(
                if covered { "covered" } else { "inactive" },
                &tape.borrow().0,
                result as u64,
                b"",
            );
        }
    }
}
pub fn all() {
    use P::*;
    for (i, (field, _)) in Head::default().fields().iter().enumerate() {
        emit("field", b"", i as u64, field.as_bytes());
    }
    cases(&[], &[], &[], Some(0));
    let head = |name| row(N::Head, &[], &[(HeadTitle, name)]);
    for status in [-1, 0, 404, 65535, 65536] {
        let mut a = head("a");
        a.1.set(HeadStatus, PropValue::Int(503));
        a.1.set(HeadEdited, PropValue::Bool(true));
        let mut b = row(
            N::Head,
            &[3],
            &[
                (HeadTitle, "b"),
                (HeadDescription, "d"),
                (HeadImage, "i"),
                (HeadCanonical, "c"),
                (HeadRobots, "r"),
            ],
        );
        b.1.set(HeadStatus, PropValue::Int(status));
        b.1.set(HeadEdited, PropValue::Bool(false));
        let mut later = head("later");
        later.1.set(HeadStatus, PropValue::Int(410));
        cases(
            &[row(N::View, &[1, 2], &[]), a, b, head("ignored"), later],
            &[77, 0, 4],
            &[],
            None,
        );
    }
    for block in [None, Some(false), Some(true)] {
        for key in ["second", "unknown"] {
            let rows = [
                row(
                    N::View,
                    &[1, 2],
                    &[(NavigationKey, key), (NavigationBack, "go")],
                ),
                row(N::View, &[3], &[(NavigationKey, "first")]),
                row(N::View, &[4], &[(NavigationKey, "second")]),
                head("first"),
                head("second"),
            ];
            cases(&rows, &[0], &[None, None, block], Some(3));
        }
    }
    let rows = [
        row(
            N::View,
            &[1, 4, 5],
            &[(NavigationKey, "r"), (NavigationBack, "")],
        ),
        row(N::View, &[2, 3], &[(AccessibilityRole, "tablist")]),
        row(
            N::View,
            &[],
            &[(AccessibilityRole, "tab"), (AccessibilityControls, "B")],
        ),
        row(
            N::View,
            &[],
            &[(AccessibilityRole, "tab"), (AccessibilityControls, "A")],
        ),
        row(N::View, &[6], &[(AccessibilityRole, "tabpanel"), (Id, "A")]),
        row(N::View, &[7], &[(AccessibilityRole, "tabpanel"), (Id, "B")]),
        row(N::View, &[8], &[(NavigationKey, "q")]),
        row(N::View, &[9], &[(NavigationKey, "r")]),
        head("hidden"),
        head("shown"),
    ];
    cases(&rows, &[0], &[], Some(8));
    // The first tablist names no panel, so the second list's panels count.
    let rows = [
        row(N::View, &[1], &[(AccessibilityRole, "tablist")]),
        row(
            N::View,
            &[],
            &[(AccessibilityRole, "tab"), (AccessibilityControls, "Z")],
        ),
        row(N::View, &[3], &[(AccessibilityRole, "tablist")]),
        row(
            N::View,
            &[],
            &[(AccessibilityRole, "tab"), (AccessibilityControls, "A")],
        ),
        row(N::View, &[], &[(AccessibilityRole, "tabpanel"), (Id, "A")]),
    ];
    cases(&rows, &[0, 2, 4], &[], None);
    // Two tabs in one list name two panels: a resumed walk keeps the first.
    let rows = [
        row(N::View, &[1, 2], &[(AccessibilityRole, "tablist")]),
        row(
            N::View,
            &[],
            &[(AccessibilityRole, "tab"), (AccessibilityControls, "A")],
        ),
        row(
            N::View,
            &[],
            &[(AccessibilityRole, "tab"), (AccessibilityControls, "B")],
        ),
        row(N::View, &[], &[(AccessibilityRole, "tabpanel"), (Id, "A")]),
        row(N::View, &[], &[(AccessibilityRole, "tabpanel"), (Id, "B")]),
    ];
    cases(&rows, &[0, 3, 4], &[], None);
    // A hidden route two levels above the head, under a panel with a
    // smaller ID than the walk's depth: the resumed ancestor path decides.
    let rows = [
        row(
            N::View,
            &[4, 1],
            &[(NavigationKey, "y"), (NavigationBack, "go")],
        ),
        row(N::View, &[2, 6], &[(AccessibilityRole, "tabpanel"), (Id, "A")]),
        row(N::View, &[3], &[(NavigationKey, "x")]),
        row(N::View, &[7], &[]),
        row(N::View, &[5], &[(AccessibilityRole, "tablist")]),
        row(
            N::View,
            &[],
            &[(AccessibilityRole, "tab"), (AccessibilityControls, "A")],
        ),
        row(N::View, &[], &[(NavigationKey, "y")]),
        head("deep"),
    ];
    cases(&rows, &[0], &[], Some(7));
    cases(&rows, &[1, 4, 5], &[], Some(9));
    // Four panels under one stack, the first with ten routes: its off
    // list (three panels and nine routes) is the widest scratch column, so
    // a walk that counts a pending route's key as no match runs out of room
    // at the width the whole transcript fits.
    let tab = |c: &'static str| row(N::View, &[], &[(AccessibilityRole, "tab"), (AccessibilityControls, c)]);
    let panel = |id: &'static str, kids: &[u32]| row(N::View, kids, &[(AccessibilityRole, "tabpanel"), (Id, id)]);
    let route = |k: &'static str, kids: &[u32]| row(N::View, kids, &[(NavigationKey, k)]);
    let rows = [
        // Panel A last, so the tab walk's stack is empty when its routes go on.
        row(N::View, &[1, 3, 4, 5, 2], &[(NavigationKey, "k"), (NavigationBack, "go")]),
        row(N::View, &[6, 7, 8, 9], &[(AccessibilityRole, "tablist")]),
        panel("A", &[10, 11, 12, 13, 14, 15, 16, 17, 18, 19]),
        panel("B", &[]),
        panel("C", &[]),
        panel("D", &[]),
        tab("A"),
        tab("B"),
        tab("C"),
        tab("D"),
        route("k", &[20]),
        route("x1", &[]),
        route("x2", &[21]),
        route("x3", &[]),
        route("x4", &[]),
        route("x5", &[]),
        route("x6", &[]),
        route("x7", &[]),
        route("x8", &[]),
        route("x9", &[]),
        head("wide"),
        row(N::View, &[], &[]),
    ];
    cases(&rows, &[0], &[], Some(20));
    cases(&rows, &[0], &[], Some(21));

    for kind in ["modal", "page"] {
        let stack = [
            row(
                N::View,
                &[1, 2, 3],
                &[(NavigationKey, "third"), (NavigationBack, "go")],
            ),
            row(N::View, &[], &[(NavigationKey, "first")]),
            row(
                N::View,
                &[],
                &[(NavigationKey, "second"), (NavigationPresentation, kind)],
            ),
            row(
                N::View,
                &[],
                &[(NavigationKey, "third"), (NavigationPresentation, "modal")],
            ),
        ];
        for pane in [false, true] {
            for id in [1, 2] {
                cases(&stack, &[0], &[None, None, Some(pane), None], Some(id));
            }
        }
    }

    // Two navigation nodes, the outer with a tab list: the inner node's
    // tab walk reads no list the outer walk left in scratch.
    let rows = [
        row(N::View, &[1, 3], &[(NavigationKey, "r"), (NavigationBack, "go")]),
        row(N::View, &[2], &[(AccessibilityRole, "tablist")]),
        row(N::View, &[], &[(AccessibilityRole, "tab"), (AccessibilityControls, "Z")]),
        row(N::View, &[4], &[(NavigationKey, "r"), (NavigationBack, "go")]),
        row(N::View, &[5], &[(NavigationKey, "s")]),
        head("inner"),
    ];
    cases(&rows, &[0], &[], Some(5));
    // A tab panel that is also a route, with more children than the
    // narrow scratch widths hold (30 against widths 1, 5 and 15).
    let kids: Vec<u32> = (4..34).collect();
    let mut rows = vec![
        row(N::View, &[1, 3], &[(NavigationKey, "p"), (NavigationBack, "go")]),
        row(N::View, &[2], &[(AccessibilityRole, "tablist")]),
        row(N::View, &[], &[(AccessibilityRole, "tab"), (AccessibilityControls, "A")]),
        row(N::View, &kids, &[(AccessibilityRole, "tabpanel"), (Id, "A"), (NavigationKey, "p")]),
    ];
    rows.extend((4..33).map(|_| row(N::View, &[], &[])));
    rows.push(head("panel"));
    cases(&rows, &[0], &[], Some(33));
    // A page beside a pane under a sheet: the stack's list joins the page
    // only when the host placed no block of its own on it.
    for list in [None, Some(false)] {
        let stack = [
            row(N::View, &[1, 2, 3], &[(NavigationKey, "third"), (NavigationBack, "go")]),
            row(N::View, &[], &[(NavigationKey, "first")]),
            row(N::View, &[], &[(NavigationKey, "second"), (NavigationPresentation, "page")]),
            row(N::View, &[], &[(NavigationKey, "third"), (NavigationPresentation, "modal")]),
        ];
        for id in [1, 2] {
            cases(&stack, &[0], &[None, list, Some(true), None], Some(id));
        }
    }
    // beside_a_pane, for an unselected route that is its stack's first,
    // reads a plain child after it once and the selected route twice.
    let rows = [
        row(N::View, &[1, 2, 3], &[(NavigationKey, "second"), (NavigationBack, "go")]),
        row(N::View, &[], &[(NavigationKey, "first")]),
        row(N::View, &[], &[]),
        row(N::View, &[], &[(NavigationKey, "second")]),
    ];
    for block in [None, Some(true)] {
        cases(&rows, &[0], &[None, None, None, block], Some(1));
    }
}
