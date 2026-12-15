type List<'a> = (&'a [Node], Binds<'a>);
type ListMut<'a> = (&'a mut [Node], Binds<'a>);
pub enum ScopedChildLists<'a> {
    Fixed {
        items: [List<'a>; 2],
        front: u8,
        back: u8,
    },
    Arms(std::slice::Iter<'a, ViewMatchArm>),
}
pub enum ScopedChildListsMut<'a> {
    Fixed {
        first: Option<ListMut<'a>>,
        second: Option<ListMut<'a>>,
    },
    Arms(std::slice::IterMut<'a, ViewMatchArm>),
}
pub struct ChildLists<'a>(ScopedChildLists<'a>);
pub struct ChildListsMut<'a>(ScopedChildListsMut<'a>);
fn pop(front: u32, back: u32, reverse: bool) -> Option<(usize, u8, u8)> {
    let mut c = k::CsWalkCursor {
        front,
        back,
        ..Default::default()
    };
    let at = k::cs_walk_pop(&mut c, reverse).unwrap();
    (at != NIL).then_some((at as usize, c.front as u8, c.back as u8))
}
impl<'a> Doc<'a> {
    fn arm(&self, id: u32) -> (u32, Binds<'a>) {
        let x = k::cs_walk_arm(id, &self.rows, &self.cells).unwrap();
        (
            x.value,
            self.binds(&[x.value, x.single, x.binds.names, x.binds.index]),
        )
    }
}
impl<'a> ScopedChildLists<'a> {
    fn pull(&mut self, rev: bool) -> Option<List<'a>> {
        Some(match self {
            Self::Fixed { items, front, back } => {
                let (i, f, b) = pop((*front).into(), (*back).into(), rev)?;
                *front = f;
                *back = b;
                items[i]
            }
            Self::Arms(it) => {
                let arm = if rev { it.next_back()? } else { it.next()? };
                let mut p = Shared::default();
                let id = p.viewmatcharm(arm);
                let (list, b) = p.d.arm(id);
                (p.lists[&list], b)
            }
        })
    }
}
impl<'a> ScopedChildListsMut<'a> {
    fn pull(&mut self, rev: bool) -> Option<ListMut<'a>> {
        match self {
            Self::Fixed { first, second } => {
                let (i, _, _) = pop(first.is_none() as u32, 1 + second.is_some() as u32, rev)?;
                [first, second][i].take()
            }
            Self::Arms(it) => {
                let arm = if rev { it.next_back()? } else { it.next()? };
                let mut p = Unique::default();
                let id = p.viewmatcharm(arm);
                let (list, b) = p.d.arm(id);
                Some((p.lists.remove(&list).unwrap(), b))
            }
        }
    }
}
impl<'a> Iterator for ScopedChildLists<'a> {
    type Item = List<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.pull(false)
    }
}
impl DoubleEndedIterator for ScopedChildLists<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.pull(true)
    }
}
impl<'a> Iterator for ScopedChildListsMut<'a> {
    type Item = ListMut<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        self.pull(false)
    }
}
impl DoubleEndedIterator for ScopedChildListsMut<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.pull(true)
    }
}
impl<'a> Iterator for ChildLists<'a> {
    type Item = &'a [Node];
    fn next(&mut self) -> Option<Self::Item> {
        self.0.pull(false).map(|p| p.0)
    }
}
impl DoubleEndedIterator for ChildLists<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.pull(true).map(|p| p.0)
    }
}
impl<'a> Iterator for ChildListsMut<'a> {
    type Item = &'a mut [Node];
    fn next(&mut self) -> Option<Self::Item> {
        self.0.pull(false).map(|p| p.0)
    }
}
impl DoubleEndedIterator for ChildListsMut<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.0.pull(true).map(|p| p.0)
    }
}
pub struct Walk<'a>(std::vec::IntoIter<&'a Node>);
impl<'a> Iterator for Walk<'a> {
    type Item = &'a Node;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}
