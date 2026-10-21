use crate::value::{HeapRef, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Projection {
    Field(String),
    Index(usize),
    Key(Value),
}

#[derive(Clone, Debug)]
pub struct Place {
    pub root: HeapRef,
    pub path: Vec<Projection>,
    pub readonly: bool,
    pub loans: Vec<u64>,
    pub read_scopes: Vec<u64>,
    pub range: Option<std::ops::Range<usize>>,
}

impl Place {
    pub fn root(root: HeapRef) -> Self {
        Self {
            root,
            path: Vec::new(),
            readonly: false,
            loans: vec![],
            read_scopes: vec![],
            range: None,
        }
    }
    pub fn references(&self, out: &mut Vec<HeapRef>) {
        out.push(self.root);
        for projection in &self.path {
            if let Projection::Key(value) = projection {
                value.references(out);
            }
        }
    }
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.root != other.root || !self.path.iter().zip(&other.path).all(|(a, b)| a == b) {
            return false;
        }
        match (
            self.path.len().cmp(&other.path.len()),
            &self.range,
            &other.range,
        ) {
            (std::cmp::Ordering::Equal, Some(a), Some(b)) => a.start < b.end && b.start < a.end,
            (std::cmp::Ordering::Less, Some(range), _) => match other.path.get(self.path.len()) {
                Some(Projection::Index(index)) => range.contains(index),
                _ => true,
            },
            (std::cmp::Ordering::Greater, _, Some(_)) => other.overlaps(self),
            _ => true,
        }
    }
}

pub type Environment = Vec<BTreeMap<String, Place>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReservationKind {
    Read,
    Exclusive,
    Iteration,
}

#[derive(Clone, Debug)]
pub struct Reservation {
    pub id: u64,
    pub place: Place,
    pub kind: ReservationKind,
}
