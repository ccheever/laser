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
}

impl Place {
    pub fn root(root: HeapRef) -> Self {
        Self {
            root,
            path: Vec::new(),
            readonly: false,
            loans: vec![],
            read_scopes: vec![],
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
        self.root == other.root && self.path.iter().zip(&other.path).all(|(a, b)| a == b)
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
