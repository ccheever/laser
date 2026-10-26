import S4Shape.V2.FunctionSplit
import Validator.Showcase.FragmentV1Rules.StoreMemory
import Validator.Lower.FragmentV1.Simulation.Statements.Memory

-- @ref LLP 0002.003#118-s4-the-route — match actual store payloads while allowing distinct locals, reads and sites.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation.Statements
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

/-- Only these data affect the byte model. Read events and source sites can differ. -/
structure Write where
  addr : Addr
  ty : Ty
  value : Value

def Write.apply (w : Write) (s : State) : State :=
  ({s with mem := w.value.write s.mem w.addr}).markInitialized w.addr w.ty.bytes

def replay (writes : List Write) (s : State) : State := writes.foldl (fun s w => w.apply s) s

def WritesWithin (allowed : Addr → Prop) (writes : List Write) : Prop :=
  ∀ w ∈ writes, ∀ j, j < w.ty.bytes → allowed (w.addr + BitVec.ofNat 64 j)

/-- A byte projection of an execution, retaining its actual access delta.
Stores are typed and nonwrapping; reads may differ between the programs. -/
inductive Trace : State → State → List Write → Prop where
  | reads {s t : State} (memory : t.mem = s.mem) (initialized : t.initialized = s.initialized)
      (delta : List Access) (accesses : t.accesses = delta ++ s.accesses)
      (readonly : ∀ e ∈ delta, e.write = false) : Trace s t []
  | store {s t : State} (w : Write) (typed : w.ty.accepts w.value = true)
      (nowrap : w.addr.toNat + w.ty.bytes ≤ 2^64)
      (event : Access) (write : event.write = true)
      (addr : event.addr = w.addr) (bytes : event.bytes = w.ty.bytes)
      (memory : t.mem = (w.apply s).mem)
      (initialized : t.initialized = (w.apply s).initialized)
      (accesses : t.accesses = event :: s.accesses) : Trace s t [w]
  | trans {s t u : State} {xs ys : List Write}
      (first : Trace s t xs) (second : Trace t u ys) : Trace s u (xs ++ ys)

variable {writes : List Write} {s t u v : State} {x : Addr} {allowed : Addr → Prop}

theorem Trace.refl (s : State) : Trace s s [] := .reads rfl rfl [] rfl (by simp)

theorem replay_append (xs ys : List Write) (s : State) :
    replay (xs ++ ys) s = replay ys (replay xs s) := List.foldl_append

theorem replay_agrees_at (writes : List Write) (s t : State) (x : Addr)
    (memory : s.mem x = t.mem x) (initialized : s.initialized x = t.initialized x) :
    (replay writes s).mem x = (replay writes t).mem x ∧
      (replay writes s).initialized x = (replay writes t).initialized x := by
  induction writes generalizing s t with
  | nil => exact ⟨memory, initialized⟩
  | cons w ws ih =>
    apply ih
    · exact value_write_congr_at w.value s.mem t.mem w.addr x memory
    · simp only [Write.apply, State.markInitialized, initialized]

theorem replay_congr (writes : List Write) (s t : State)
    (memory : s.mem = t.mem) (initialized : s.initialized = t.initialized) :
    (replay writes s).mem = (replay writes t).mem ∧
      (replay writes s).initialized = (replay writes t).initialized := by
  exact ⟨funext fun x => (replay_agrees_at writes s t x
    (congrFun memory x) (congrFun initialized x)).1,
    funext fun x => (replay_agrees_at writes s t x
      (congrFun memory x) (congrFun initialized x)).2⟩

theorem Trace.model (h : Trace s t writes) :
    t.mem = (replay writes s).mem ∧ t.initialized = (replay writes s).initialized := by
  induction h with
  | reads memory initialized => exact ⟨memory, initialized⟩
  | store w _ _ _ _ _ _ memory initialized => exact ⟨memory, initialized⟩
  | @trans s t u xs ys _ _ first second =>
    rw [replay_append]
    have congr := replay_congr ys t (replay xs s) first.1 first.2
    exact ⟨second.1.trans congr.1, second.2.trans congr.2⟩

/-- Equal payloads transport pointwise agreement, including arbitrary caller
bytes outside the source, outputs and pool regions. -/
theorem traces_agree (first : Trace s t writes) (second : Trace v u writes)
    (memory : s.mem x = v.mem x) (initialized : s.initialized x = v.initialized x) :
    t.mem x = u.mem x ∧ t.initialized x = u.initialized x := by
  have equal := replay_agrees_at writes s v x memory initialized
  exact ⟨(congrFun first.model.1 x).trans (equal.1.trans (congrFun second.model.1 x).symm),
    (congrFun first.model.2 x).trans (equal.2.trans (congrFun second.model.2 x).symm)⟩

/-- Each model store is backed by a write in the actual access prefix. -/
theorem Trace.logged (h : Trace s t writes) :
    ∃ delta, t.accesses = delta ++ s.accesses ∧
      ∀ w ∈ writes, ∃ e ∈ delta,
        e.write = true ∧ e.addr = w.addr ∧ e.bytes = w.ty.bytes := by
  induction h with
  | reads _ _ delta accesses _ => exact ⟨delta, accesses, by simp⟩
  | store w _ _ event write addr bytes _ _ accesses =>
    refine ⟨[event], by simpa using accesses, ?_⟩
    intro v member
    have eq : v = w := List.mem_singleton.mp member
    subst v
    exact ⟨event, by simp, write, addr, bytes⟩
  | @trans s t u xs ys _ _ first second =>
    obtain ⟨ds,hs,first⟩ := first
    obtain ⟨dt,ht,second⟩ := second
    refine ⟨dt ++ ds, by rw [ht,hs,List.append_assoc], ?_⟩
    intro w member
    rcases List.mem_append.mp member with member | member
    · obtain ⟨event,he,hwrite,haddr,hbytes⟩ := first w member
      exact ⟨event,List.mem_append_right _ he,hwrite,haddr,hbytes⟩
    · obtain ⟨event,he,hwrite,haddr,hbytes⟩ := second w member
      exact ⟨event,List.mem_append_left _ he,hwrite,haddr,hbytes⟩

/-- An existing contract's access bound also bounds the extracted store model. -/
theorem Trace.within_of_log (h : Trace s t writes)
    (accesses : t.accesses = delta ++ s.accesses)
    (bounded : ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes →
      allowed (e.addr + BitVec.ofNat 64 j)) : WritesWithin allowed writes := by
  obtain ⟨ds,hs,logged⟩ := h.logged
  have same : ds = delta := List.append_cancel_right (hs.symm.trans accesses)
  subst ds
  intro w member j hj
  obtain ⟨e,he,write,addr,bytes⟩ := logged w member
  rw [← addr]
  exact bounded e he write j (bytes ▸ hj)

theorem Trace.byteEffect (h : Trace s t writes) (bounded : WritesWithin allowed writes) :
    ByteEffect allowed s t := by
  induction h with
  | reads memory initialized delta accesses readonly =>
    refine ⟨fun _ _ => ⟨congrFun memory _, congrFun initialized _⟩,
      fun x hx => (congrFun initialized x).trans hx, delta, accesses, ?_⟩
    intro event member write
    have := readonly event member
    simp_all
  | @store s t w typed nowrap event write addr bytes memory initialized accesses =>
    have covered : ∀ j, j < w.ty.bytes → allowed (w.addr + BitVec.ofNat 64 j) :=
      bounded w (by simp)
    refine ⟨?_, ?_, [event], by simpa using accesses, ?_⟩
    · intro x outside
      refine ⟨(congrFun memory x).trans
        (typed_write_frame w.ty w.value s.mem w.addr x typed ?_), ?_⟩
      · intro j hj eq
        exact outside (eq ▸ covered j hj)
      · rw [congrFun initialized x]
        change ((decide (w.addr.toNat ≤ x.toNat) &&
          decide (x.toNat < w.addr.toNat + w.ty.bytes)) || s.initialized x) = s.initialized x
        have off : ¬ (w.addr.toNat ≤ x.toNat ∧ x.toNat < w.addr.toNat + w.ty.bytes) := by
          rintro ⟨lo, hi⟩
          have address : w.addr + BitVec.ofNat 64 (x.toNat - w.addr.toNat) = x := by
            apply BitVec.eq_of_toNat_eq
            rw [Lower.add_toNat _ _ (by omega)]
            omega
          exact outside (address ▸ covered _ (by omega))
        have test : (decide (w.addr.toNat ≤ x.toNat) &&
            decide (x.toNat < w.addr.toNat + w.ty.bytes)) = false := by
          apply Bool.eq_false_iff.mpr
          intro both
          exact off ⟨of_decide_eq_true (Bool.and_eq_true_iff.mp both).1,
            of_decide_eq_true (Bool.and_eq_true_iff.mp both).2⟩
        rw [test, Bool.false_or]
    · intro x hx
      rw [congrFun initialized x]
      simp only [Write.apply, State.markInitialized, hx, Bool.or_true]
    · intro e member _ j hj
      have eq : e = event := List.mem_singleton.mp member
      subst e
      rw [bytes] at hj
      rw [addr]
      exact covered j hj
  | @trans s t u xs ys _ _ first second =>
    exact first (fun w hw => bounded w (List.mem_append_left _ hw)) |>.trans
      (second (fun w hw => bounded w (List.mem_append_right _ hw)))

theorem Trace.initialized_mono (h : Trace s t writes) (initial : s.initialized x = true) :
    t.initialized x = true :=
  (h.byteEffect (allowed := fun _ => True) (fun _ _ _ _ => True.intro)).2.1 x initial

#print axioms traces_agree
#print axioms Trace.byteEffect
end S4Shape.V2.ScanMemory
