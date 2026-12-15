//! Optional sections of a pooled field record, adapted over the K port in
//! examples/exact3/engine/core/fields/properties.lsrk. The K record holds the choice,
//! carried-column and choice-pair sections; the only part the adapter keeps beside it
//! is the carried set's shared handle, which `Properties::carried` lends.
use super::{CoreFault, Fields};
use alloc::{boxed::Box, rc::Rc, string::String, vec::Vec};
use core::{any::Any, fmt};

pub(crate) trait Part: Any + fmt::Debug {
    fn bit(&self) -> u8;
    fn same(&self, other: &dyn Part) -> bool;
    fn bytes(&self) -> usize;
    fn encode(&self, bytes: &mut Vec<u8>);
}

#[derive(Clone, Debug)]
pub(crate) enum Retained {
    Plain(Fields),
    Extended(Box<(Fields, Vec<Rc<dyn Part>>)>),
}

const _: () = assert!(size_of::<Retained>() == size_of::<Fields>());

impl PartialEq for Retained {
    fn eq(&self, other: &Self) -> bool {
        core_k::core_fields_equal(&self.k, &other.k).unwrap()
    }
}
impl Eq for Retained {}
impl Default for Retained {
    fn default() -> Self {
        Self::Plain(Fields::default())
    }
}
impl core::ops::Deref for Retained {
    type Target = Fields;
    fn deref(&self) -> &Fields {
        match self {
            Self::Plain(f) => f,
            Self::Extended(row) => &row.0,
        }
    }
}
impl core::ops::DerefMut for Retained {
    fn deref_mut(&mut self) -> &mut Fields {
        match self {
            Self::Plain(f) => f,
            Self::Extended(row) => &mut row.0,
        }
    }
}
impl Retained {
    pub(super) fn parts(&self) -> &[Rc<dyn Part>] {
        match self {
            Self::Plain(_) => &[],
            Self::Extended(row) => &row.1,
        }
    }
    pub(crate) fn part<T: Part>(&self) -> Option<&T> {
        self.parts()
            .iter()
            .find_map(|p| (&**p as &dyn Any).downcast_ref())
    }
    /// One K write of the record. True where the record changed; a record that
    /// loses its last field and section is the default record.
    pub(crate) fn k_update(
        &mut self,
        op: u32,
        field: u16,
        a: u32,
        b: u32,
        text: &[u8],
    ) -> Result<bool, CoreFault> {
        let old = &self.k;
        let next = super::columns::k_build(old.len() + text.len() + 32, |dst| {
            core_k::core_fields_update(old, op, field.into(), a, b, text, dst).unwrap()
        })?;
        match next {
            None => Ok(false),
            Some(k) if k.is_empty() => {
                *self = Self::default();
                Ok(true)
            }
            Some(k) => {
                self.k = k.into_boxed_slice();
                Ok(true)
            }
        }
    }
    /// The carried set K holds and the shared handle the adapter lends for it.
    pub(crate) fn replace_columns(
        &mut self,
        set: &[u8],
        value: Option<Rc<dyn Part>>,
    ) -> Result<(), CoreFault> {
        self.k_update(7, 0, 0, 0, set)?;
        if let Self::Plain(fields) = self {
            let Some(value) = value else { return Ok(()) };
            let mut parts = Vec::new();
            parts.try_reserve_exact(1)?;
            parts.push(value);
            *self = Self::Extended(Box::new((core::mem::take(fields), parts)));
        } else if let Self::Extended(row) = self {
            match value {
                Some(v) => row.1[0] = v,
                None => *self = Self::Plain(core::mem::take(&mut row.0)),
            }
        }
        Ok(())
    }
    pub(super) fn choice(&self, field: u16) -> Option<u32> {
        let r = core_k::core_fields_choice(&self.k, field.into()).unwrap();
        (r >> 32 != 0).then_some(r as u32)
    }
    pub(super) fn choice_pair(&self, field: u16) -> Option<[u32; 2]> {
        let mut pair = [0u32; 2];
        core_k::core_fields_choice_pair(&self.k, field.into(), &mut pair)
            .unwrap()
            .then_some(pair)
    }
}

pub(crate) struct Choice(pub u16, pub u32);
impl super::Change for Choice {
    fn apply(&self, record: &mut Retained) -> Result<(), CoreFault> {
        record.k_update(3, self.0, self.1, 0, &[]).map(|_| ())
    }
    fn apply_changed(&self, record: &mut Retained) -> Result<bool, CoreFault> {
        record.k_update(3, self.0, self.1, 0, &[])
    }
    fn refused(&self) -> Option<String> {
        None
    }
}

pub(crate) struct ClearChoice(pub u16);
impl super::Change for ClearChoice {
    fn apply(&self, record: &mut Retained) -> Result<(), CoreFault> {
        record.k_update(4, self.0, 0, 0, &[]).map(|_| ())
    }
    fn apply_changed(&self, record: &mut Retained) -> Result<bool, CoreFault> {
        record.k_update(4, self.0, 0, 0, &[])
    }
    fn refused(&self) -> Option<String> {
        None
    }
}

pub(crate) struct ChoicePair(pub u16, pub [u32; 2]);
impl super::Change for ChoicePair {
    fn apply(&self, record: &mut Retained) -> Result<(), CoreFault> {
        record.k_update(5, self.0, self.1[0], self.1[1], &[]).map(|_| ())
    }
    fn apply_changed(&self, record: &mut Retained) -> Result<bool, CoreFault> {
        record.k_update(5, self.0, self.1[0], self.1[1], &[])
    }
    fn refused(&self) -> Option<String> {
        None
    }
}

pub(crate) struct ClearChoicePair(pub u16);
impl super::Change for ClearChoicePair {
    fn apply(&self, record: &mut Retained) -> Result<(), CoreFault> {
        record.k_update(6, self.0, 0, 0, &[]).map(|_| ())
    }
    fn apply_changed(&self, record: &mut Retained) -> Result<bool, CoreFault> {
        record.k_update(6, self.0, 0, 0, &[])
    }
    fn refused(&self) -> Option<String> {
        None
    }
}
