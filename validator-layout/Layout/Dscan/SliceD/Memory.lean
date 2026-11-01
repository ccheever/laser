import Layout.Dscan.SliceD.Regions
import Layout.Dscan.SliceD.Rules

/-! [inferred] A typed data access either retains a fixed address or reads a
bounded translated pool interval. Stores always retain their addresses.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — transport every accessed byte rather than equating opaque pointers.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

def AccessMove {c : Candidate} {e : Entry c} (p : Pairing e)
    (load : Bool) (oldAddress newAddress : Addr) (bytes : Nat) : Prop :=
  (oldAddress = newAddress ∧ ∀ byte, byte < bytes → FixedByte p.a (oldAddress+BitVec.ofNat 64 byte)) ∨
  (load = true ∧ ∃ offset : Nat, oldAddress = p.policy.oldPool+BitVec.ofNat 64 offset ∧
    newAddress = p.policy.newPool+BitVec.ofNat 64 offset ∧ offset+bytes ≤ 309)

theorem normal_memory_move {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (rel : Dscan.Related run typing k s t) (env : AddressUse.Env)
    (state : AddressUse.Related p.resume p.policy.oldPool p.policy.newPool
      (p.policy.LiveRel p.resume s.initialized) env s.machine t.machine)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Arm64.Address) (rule : Rule)
    (checked : checkRule (SPromote.Context.links.map (BitVec.ofNat 64)).toArray env
      (.memory load size rt rn mode) (.memory load size rt rn mode) rule = true)
    (access : Guards p.policy p.resume (.memory load size rt rn mode)
      (.memory load size rt rn mode) rule s.machine t.machine)
    (safe : AccessAllowed s ⟨load,(Arm64.address s.machine rn mode).1,size.bytes⟩) :
    AccessMove p load (Arm64.address s.machine rn mode).1 (Arm64.address t.machine rn mode).1 size.bytes := by
  cases mode with
  | offset off =>
    cases rule <;>
      simp only [checkRule,checkPure,pureEffect,Bool.and_eq_true,decide_eq_true_eq,
        beq_iff_eq,Bool.or_eq_true,Bool.false_eq_true,and_assoc,and_true,and_false] at checked
    case save =>
      obtain ⟨rfl,rfl,rfl,rfl,_,base,_⟩ := checked
      refine Or.inl ⟨?_,store_fixed rel _ _ safe⟩
      simp only [Arm64.address]
      rw [state.read_data 6 base true]
    case restore =>
      obtain ⟨rfl,rfl,rfl,rfl,_,base⟩ := checked
      refine Or.inl ⟨?_,slot_fixed p _ access⟩
      simp only [Arm64.address]
      rw [state.read_data 6 base true]
    case load =>
      obtain ⟨rfl,base⟩ := checked
      refine Or.inl ⟨?_,?_⟩
      · simp only [Arm64.address]; rw [state.read_data rn base true]
      · intro byte bound
        have keep := access byte bound
        rw [p.keep] at keep
        exact keep.1
    case store =>
      obtain ⟨rfl,base,_⟩ := checked
      refine Or.inl ⟨?_,store_fixed rel _ _ safe⟩
      simp only [Arm64.address]; rw [state.read_data rn base true]
    case poolLoad =>
      obtain ⟨rfl,valid,base⟩ := checked
      obtain ⟨offset,oldAddress,bound⟩ := access
      have pointers := state.read_kind rn valid
      rw [base] at pointers
      have readSP (u : Arm64.State) : u.readX rn true = u.readX rn := by simp [State.readX,valid]
      simp only [Arm64.address,readSP] at oldAddress ⊢
      refine Or.inr ⟨rfl,offset,oldAddress,pool_translate _ _ _ _ off offset pointers oldAddress,?_⟩
      simpa only [p.poolBytes] using bound
  | _ => cases rule <;> simp [checkRule,checkPure,pureEffect] at checked

theorem indexed_memory_move {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (rel : Dscan.Related run typing k s t) (env : AddressUse.Env)
    (state : AddressUse.Related p.resume p.policy.oldPool p.policy.newPool
      (p.policy.LiveRel p.resume s.initialized) env s.machine t.machine)
    (load : Bool) (size : Size) (rt rn : Reg) (mode : Arm64.Address) (rule : IndexedRule)
    (checked : checkIndexed env (.memory load size rt rn mode) (.memory load size rt rn mode) rule = true)
    (access : indexedGuards p.policy (.memory load size rt rn mode) rule s.machine)
    (safe : AccessAllowed s ⟨load,(Arm64.address s.machine rn mode).1,size.bytes⟩) :
    AccessMove p load (Arm64.address s.machine rn mode).1 (Arm64.address t.machine rn mode).1 size.bytes := by
  cases mode with
  | reg rm ext amount =>
    simp only [checkIndexed,Bool.and_eq_true,decide_eq_true_eq,true_and] at checked
    obtain ⟨index,checked⟩ := checked
    have indexEq := state.read_data rm (beq_iff_eq.mp index)
    cases rule <;> simp only [Bool.and_eq_true,Bool.not_eq_true',beq_iff_eq,decide_eq_true_eq] at checked
    case load =>
      obtain ⟨rfl,base⟩ := checked
      refine Or.inl ⟨?_,?_⟩
      · simp only [Arm64.address,indexEq,state.read_data rn base true]
      · intro byte bound
        have keep := access byte bound
        rw [p.keep] at keep
        exact keep.1
    case store =>
      obtain ⟨⟨rfl,base⟩,_⟩ := checked
      refine Or.inl ⟨?_,store_fixed rel _ _ safe⟩
      simp only [Arm64.address,indexEq,state.read_data rn base true]
    case poolLoad =>
      obtain ⟨⟨rfl,valid⟩,base⟩ := checked
      obtain ⟨offset,oldAddress,bound⟩ := access
      have pointers := state.read_kind rn valid
      rw [base] at pointers
      have readSP (u : Arm64.State) : u.readX rn true = u.readX rn := by simp [State.readX,valid]
      refine Or.inr ⟨rfl,offset,?_,?_,?_⟩
      · simpa only [Arm64.address,readSP] using oldAddress
      · simp only [Arm64.address,readSP,←indexEq]
        exact pool_translate _ _ _ _ _ offset pointers oldAddress
      · simpa only [p.poolBytes] using bound
  | _ => simp [checkIndexed] at checked

theorem memory_move {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (rel : Dscan.Related run typing k s t) (load : Bool) (size : Size) (rt rn : Reg) (mode : Arm64.Address)
    (checked : siteCheck (typing.env k) (.memory load size rt rn mode) = true)
    (access : AccessAt p (typing.env k) (.memory load size rt rn mode) s)
    (safe : AccessAllowed s ⟨load,(Arm64.address s.machine rn mode).1,size.bytes⟩) :
    AccessMove p load (Arm64.address s.machine rn mode).1 (Arm64.address t.machine rn mode).1 size.bytes := by
  cases atSite : site (typing.env k) (.memory load size rt rn mode) with
  | indexed rule =>
    exact indexed_memory_move rel _ rel.state load size rt rn mode rule
      (by simpa only [siteCheck,atSite] using checked)
      (by simpa only [AccessAt,atSite] using access) safe
  | normal rule =>
    have accepted : checkRule (SPromote.Context.links.map (BitVec.ofNat 64)).toArray
        (typing.env k) (.memory load size rt rn mode) (.memory load size rt rn mode) rule = true :=
      by simpa only [siteCheck,atSite] using checked
    apply normal_memory_move rel _ rel.state load size rt rn mode rule accepted ?_ safe
    exact (normal_guards p (typing.env k) _ rule s t rfl atSite accepted access).1

theorem size_positive (size : Size) : 0 < size.bytes := by cases size <;> decide

theorem data_safe_stores {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (checked : check c = true) (rel : Dscan.Related run typing k s t) (i : Instr)
    (kind : stepClass i = .data) (typed : siteCheck (typing.env k) i = true)
    (access : AccessAt p (typing.env k) i s)
    (safe : ∀ event ∈ Lower.accesses i s.machine, AccessAllowed s event) :
    (∀ event ∈ Lower.accesses i t.machine, AccessAllowed t event) ∧
      Conformance.stores i s.machine = Conformance.stores i t.machine := by
  cases i with
  | memory load size rt rn mode =>
    have allowed := safe _ (List.mem_singleton_self _)
    have move := memory_move rel load size rt rn mode typed access allowed
    constructor
    · intro event member
      have same := List.mem_singleton.mp member
      subst event
      rcases move with ⟨address,fixed⟩ | ⟨rfl,offset,oldAddress,newAddress,bound⟩
      · rw [←address]
        exact fixed_access rel _ (size_positive size) allowed fixed
      · rw [newAddress]
        apply pool_access checked rel offset size.bytes (size_positive size) bound
        rwa [←oldAddress]
    · cases load
      · rcases move with ⟨address,_⟩ | ⟨impossible,_⟩
        · simp only [Conformance.stores,address]
        · contradiction
      · rfl
  | pair load width rt rt2 rn mode =>
    simp [siteCheck,site,checkRule,checkPure,pureEffect] at typed
  | literal vector rt off => contradiction
  | _ => exact ⟨by simp [Lower.accesses],rfl⟩

#print axioms data_safe_stores
end Layout.Dscan.SliceD
