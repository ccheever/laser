//! Objects: members in their order, and an index by name once there are many.

use std::hash::{BuildHasher, RandomState};
use std::mem;

use crate::document::{Span, ValueId, narrow};

/// Up to so many members, looking at each of them is as quick as an index.
const MAX_WITHOUT_INDEX: usize = 16;

#[derive(Clone, Copy)]
pub struct Member {
    pub name: Span,
    pub value: ValueId,
}

/// What it takes to compare and hash names, which lie in the text of the document.
#[derive(Clone, Copy)]
pub struct Names<'a> {
    pub text: &'a [u8],
    pub hasher: &'a RandomState,
}

impl<'a> Names<'a> {
    fn get(self, member: &Member) -> &'a [u8] {
        &self.text[member.name.range()]
    }

    fn hash(self, name: &[u8]) -> u32 {
        self.hasher.hash_one(name) as u32
    }
}

/// No two members have the same name.
pub struct Object {
    members: Vec<Member>,
    /// There from the moment a member is added to `MAX_WITHOUT_INDEX` others. Boxed, because
    /// most objects are small and do without.
    index: Option<Box<Index>>,
}

impl Object {
    pub fn with_capacity(members: usize) -> Self {
        Object {
            members: Vec::with_capacity(members),
            index: None,
        }
    }

    pub fn members(&self) -> &[Member] {
        &self.members
    }

    pub fn shrink_to_fit(&mut self) {
        self.members.shrink_to_fit();
    }

    pub fn find(&self, name: &[u8], names: Names) -> Option<ValueId> {
        self.position(name, names).map(|at| self.members[at].value)
    }

    fn position(&self, name: &[u8], names: Names) -> Option<usize> {
        let is_wanted = |member: &Member| names.get(member) == name;
        match &self.index {
            Some(index) => index.find(names.hash(name), |at| is_wanted(&self.members[at])),
            None => self.members.iter().position(is_wanted),
        }
    }

    /// Adds the member at the end, or, if there is one with this name, gives that one the value.
    /// Says whether it is new.
    pub fn insert(&mut self, member: Member, names: Names) -> bool {
        if self.index.is_none() && self.members.len() == MAX_WITHOUT_INDEX {
            self.index = Some(Box::new(Index::new(&self.members, names)));
        }
        let name = names.get(&member);
        let found = match &mut self.index {
            Some(index) => {
                let hash = names.hash(name);
                let found = index.find(hash, |at| names.get(&self.members[at]) == name);
                if found.is_none() {
                    index.push(hash, self.members.len());
                }
                found
            }
            None => self
                .members
                .iter()
                .position(|other| names.get(other) == name),
        };
        match found {
            Some(at) => self.members[at].value = member.value,
            None => self.members.push(member),
        }
        found.is_none()
    }

    /// Takes the member out and says whether it was there. Takes time in proportion to the
    /// number of members, because those behind it move up.
    pub fn remove(&mut self, name: &[u8], names: Names) -> bool {
        let Some(at) = self.position(name, names) else {
            return false;
        };
        self.members.remove(at);
        if let Some(index) = &mut self.index {
            index.remove(names.hash(name), at);
        }
        true
    }
}

/// Finds members by the hash of their name: a table with open addressing and linear probing.
/// At least a quarter of the slots is free, so every search ends.
struct Index {
    /// As many as a power of two.
    slots: Vec<Slot>,
}

#[derive(Clone, Copy)]
struct Slot {
    hash: u32,
    /// The place of the member in the object, or `FREE`.
    member: u32,
}

const FREE: u32 = u32::MAX;

impl Slot {
    const EMPTY: Slot = Slot {
        hash: 0,
        member: FREE,
    };
}

impl Index {
    /// An index of these members, with room for as many as their vector has room for.
    fn new(members: &Vec<Member>, names: Names) -> Self {
        let slots = (members.capacity() * 4 / 3 + 1).next_power_of_two();
        let mut index = Index {
            slots: vec![Slot::EMPTY; slots],
        };
        for (at, member) in members.iter().enumerate() {
            index.push(names.hash(names.get(member)), at);
        }
        index
    }

    /// Where the search for a hash starts.
    fn home(&self, hash: u32) -> usize {
        hash as usize & (self.slots.len() - 1)
    }

    fn after(&self, at: usize) -> usize {
        (at + 1) & (self.slots.len() - 1)
    }

    /// The member with this hash for which `is_wanted` holds.
    fn find(&self, hash: u32, is_wanted: impl Fn(usize) -> bool) -> Option<usize> {
        let mut at = self.home(hash);
        loop {
            let slot = self.slots[at];
            if slot.member == FREE {
                return None;
            }
            if slot.hash == hash && is_wanted(slot.member as usize) {
                return Some(slot.member as usize);
            }
            at = self.after(at);
        }
    }

    /// Enters a member that stands behind the `member` others.
    fn push(&mut self, hash: u32, member: usize) {
        if (member + 1) * 4 > self.slots.len() * 3 {
            let more = vec![Slot::EMPTY; self.slots.len() * 2];
            for slot in mem::replace(&mut self.slots, more) {
                if slot.member != FREE {
                    self.enter(slot);
                }
            }
        }
        self.enter(Slot {
            hash,
            member: narrow(member),
        });
    }

    fn enter(&mut self, slot: Slot) {
        let mut at = self.home(slot.hash);
        while self.slots[at].member != FREE {
            at = self.after(at);
        }
        self.slots[at] = slot;
    }

    /// Takes out a member that is there. Those behind it are then one place further to the front.
    fn remove(&mut self, hash: u32, member: usize) {
        let member = narrow(member);
        let mut gap = self.home(hash);
        while self.slots[gap].member != member {
            gap = self.after(gap);
        }
        // No search may stop at the gap, so whatever was put behind it only because the place was
        // taken moves into it, which leaves the next gap.
        let mask = self.slots.len() - 1;
        let mut at = self.after(gap);
        while self.slots[at].member != FREE {
            let from_home = at.wrapping_sub(self.home(self.slots[at].hash)) & mask;
            let from_gap = at.wrapping_sub(gap) & mask;
            if from_home >= from_gap {
                self.slots[gap] = self.slots[at];
                gap = at;
            }
            at = self.after(at);
        }
        self.slots[gap] = Slot::EMPTY;

        for slot in &mut self.slots {
            if slot.member != FREE && slot.member > member {
                slot.member -= 1;
            }
        }
    }
}
