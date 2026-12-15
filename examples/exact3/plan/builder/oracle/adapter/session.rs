//! Present the stock constructor and typed signatures over a K session.
use crate::asm::Asm;
use crate::generated::*;
use crate::value::Value;
use crate::{Bytes, Code, IconPathId, Plan, PlanError, StrId};
use plan_builder_k::host::Session;
use std::cell::{OnceCell, RefCell};

// FACE_DECLARATION

/// Owns the construction session and a lazy read-only view.
pub struct PlanBuilder {
    session: RefCell<Session>,
    view: OnceCell<Plan>,
}

impl std::fmt::Debug for PlanBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlanBuilder").field("plan", self.plan()).finish_non_exhaustive()
    }
}

impl Default for PlanBuilder {
    fn default() -> Self {
        let mut b = Self::fresh();
        assert!(b.session.get_mut().blank(0).unwrap());
        b
    }
}

fn pair(at: u32, length: u32) -> u64 {
    u64::from(at) | (u64::from(length) << 32)
}

#[derive(Default)]
struct Frame {
    words: Vec<u64>,
    blob: Vec<u8>,
}

impl Frame {
    fn bytes(&mut self, data: &[u8]) {
        self.words.push(pair(self.blob.len().try_into().unwrap(), data.len().try_into().unwrap()));
        self.blob.extend(data);
    }
}

impl PlanBuilder {
    fn fresh() -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self { session: RefCell::new(session), view: OnceCell::new() }
    }

    /// Initialize a plan, including the eight generic stacks.
    pub fn new(kernel_schema_digest: u64, compiler_identity: u64) -> Self {
        let mut b = Self::fresh();
        assert!(b.session.get_mut().begin(0, kernel_schema_digest, compiler_identity).unwrap());
        b
    }

    /// Transfer an existing plan to a fresh session.
    pub fn from_plan(plan: Plan) -> Self {
        let mut b = Self::fresh();
        let (fields, rows, text) = crate::builder_carrier::columns(&plan);
        let flags = crate::builder_carrier::presence(&plan);
        assert!(b.session.get_mut().resume(0, &fields, &flags, &rows, &text, &plan.data, &plan.code).unwrap());
        b
    }

    /// Read the current candidate.
    pub fn plan(&self) -> &Plan {
        self.view.get_or_init(|| self.read().unwrap())
    }

    /// Consume the session and publish only a validated plan.
    pub fn finish(mut self) -> Result<Plan, PlanError> {
        let mut sizes = [0; 4];
        let s = self.session.get_mut();
        assert!(s.need(0, &mut sizes).unwrap());
        let mut text = vec![0; sizes[0] as usize];
        let mut data = vec![0; sizes[1] as usize];
        let mut code = vec![0; sizes[2] as usize];
        let mut scratch = vec![0; sizes[3] as usize];
        let mut words = [0; 10];
        let tag = s.publish(0, &mut text, &mut data, &mut code, &mut scratch, &mut words).unwrap();
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| eprintln!("K builder publish returned"));
        if tag != 0 {
            return Err(crate::builder_carrier::rejection(tag, &words, &text));
        }
        self.read()
    }

    fn read(&self) -> Result<Plan, PlanError> {
        use crate::builder_carrier::span;
        use std::borrow::Cow;
        let mut payload = Vec::new();
        let mut owned = Vec::new();
        let mut w = [0; 24 + 3 * table_id::COUNT];
        let mut session = self.session.borrow_mut();
        let mut tag = session.snapshot(0, &mut w, &mut payload, &mut owned).unwrap();
        if tag == 36 {
            payload.resize(w[10] as usize, 0);
            owned.resize(w[11] as usize, 0);
            tag = session.snapshot(0, &mut w, &mut payload, &mut owned).unwrap();
        }
        assert_eq!(tag, 0);
        let lent: Option<&'static [u8]> = None;
        let bytes = owned.as_slice();
        // PROJECT_CANDIDATE
    }

    // FORWARDERS
}
