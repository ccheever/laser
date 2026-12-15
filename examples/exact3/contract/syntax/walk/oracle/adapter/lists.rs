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
fn fixed_pop(front: &mut u8, back: &mut u8, reverse: bool) -> Option<usize> {
    let mut c = k::CsWalkCursor {
        front: (*front).into(),
        back: (*back).into(),
        ..Default::default()
    };
    let r = k::cs_walk_fixed_pop(&mut c, reverse).unwrap();
    *front = c.front.try_into().unwrap();
    *back = c.back.try_into().unwrap();
    if r.status != 0 {
        panic!(
            "index out of bounds: the len is 2 but the index is {}",
            r.value
        );
    }
    (r.value != NIL).then_some(r.value as usize)
}
fn arm_back(len: usize, reverse: bool) -> Option<bool> {
    let mut c = k::CsWalkCursor {
        back: len.try_into().unwrap(),
        ..Default::default()
    };
    let i = k::cs_walk_pop(&mut c, reverse).unwrap();
    (i != NIL).then_some(i != 0)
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
            Self::Fixed { items, front, back } => items[fixed_pop(front, back, rev)?],
            Self::Arms(it) => {
                let arm = if arm_back(it.len(), rev)? {
                    it.next_back()?
                } else {
                    it.next()?
                };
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
                let mut front = u8::from(first.is_none());
                let mut back = 1 + u8::from(second.is_some());
                let i = fixed_pop(&mut front, &mut back, rev)?;
                [first, second][i].take()
            }
            Self::Arms(it) => {
                let arm = if arm_back(it.len(), rev)? {
                    it.next_back()?
                } else {
                    it.next()?
                };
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
