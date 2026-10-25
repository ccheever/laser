import Validator.Showcase.LexerCore.RootRecovery.Memory

/-!
[inferred] One record-address lemma is instantiated for the three existing root
descriptors. Read initialization is checked separately from writable capacity.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact saved, levels and refusal regions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.Symbolic Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def recordLookup (b : Buffer) (l : Layout) (name : Name) (i : Nat) (field : Name) :
    EvalM (Buffer × Field × Addr) := do
  if name = b.name ∧ i < b.length then
    let fld ← (l.fields.find? (·.name == field)).toExcept "unknown record field"
    pure (b,fld,BitVec.ofNat 64 (b.base.toNat+i*l.stride+fld.offset))
  else throw "record index outside allocation"

structure RecordFacts (a : EntryInput) (c : Config) (b : Buffer) (l : Layout) (r : Region) : Prop where
  descriptor : c.frame.buffer b.name = .ok b
  layout : lexerS3.layout b.layout = .ok l
  valid : l.valid = true
  stride : 0 < l.stride
  fieldBound : ∀ fld ∈ l.fields, fld.offset+fld.ty.bytes ≤ l.stride
  fieldPositive : ∀ fld ∈ l.fields, 0 < fld.ty.bytes
  member : r ∈ entryRegions lexerS3 a
  regionName : r.name = b.region
  role : r.role = b.role
  base : r.base = b.base
  bytes : r.bytes = b.length*l.stride
  writable : b.writable = true
  regionWritable : r.writable = true
  notSource : b.role ≠ .source
  notConstant : b.role ≠ .constant
  nowrap : r.NoWrap
  align : b.base.toNat % l.alignment = 0
  compatible : ∀ q ∈ entryRegions lexerS3 a, ∀ t ∈ entryRegions lexerS3 a, q ≠ t → q.Compatible t

theorem recordLookup_sound (h : RecordFacts a c b l r) :
    LookupSound lexerS3 a c.frame (recordLookup b l) := by
  have facts : ∀ name i field found fld addr,
      recordLookup b l name i field = .ok (found,fld,addr) →
      name = b.name ∧ i < b.length ∧ found = b ∧
      l.fields.find? (·.name == field) = some fld ∧
      addr = BitVec.ofNat 64 (b.base.toNat+i*l.stride+fld.offset) ∧ fld ∈ l.fields := by
    intro name i field found fld addr run
    unfold recordLookup at run
    split at run
    next good =>
      rcases bind_ok.mp run with ⟨f,hf,run⟩
      have find : l.fields.find? (·.name == field) = some f := by
        cases he : l.fields.find? (·.name == field) <;> simp_all [Option.toExcept]
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl,rfl⟩
      exact ⟨good.1,good.2,rfl,find,rfl,List.mem_of_find?_eq_some find⟩
    next bad => contradiction
  have nowrap : b.base.toNat+b.length*l.stride ≤ 2^64 := by
    simpa only [Region.NoWrap,h.base,h.bytes] using h.nowrap
  have source : (b.role != BufferRole.source) = true := by
    cases roleEq : b.role <;> first | rfl | exact (h.notSource roleEq).elim
  have constant : (b.role != BufferRole.constant) = true := by
    cases roleEq : b.role <;> first | rfl | exact (h.notConstant roleEq).elim
  have bounds : ∀ i fld, i < b.length → fld ∈ l.fields →
      b.base.toNat+i*l.stride+fld.offset+fld.ty.bytes ≤ b.base.toNat+b.length*l.stride ∧
      (BitVec.ofNat 64 (b.base.toNat+i*l.stride+fld.offset)).toNat = b.base.toNat+i*l.stride+fld.offset := by
    intro i fld hi hf
    have index := Nat.mul_le_mul_right l.stride (show i+1 ≤ b.length by omega)
    simp only [Nat.add_mul,Nat.one_mul] at index
    have field := h.fieldBound fld hf
    have positive := h.fieldPositive fld hf
    constructor
    · omega
    · exact Nat.mod_eq_of_lt (by omega)
  have address : ∀ s name idx field i found fld addr write,
      (FragmentV1.eval c.frame s idx >>= Value.asNat) = .ok i →
      recordLookup b l name i field = .ok (found,fld,addr) →
      (write = false → initializedRange s addr fld.ty.bytes = true) →
      accessAddress lexerS3 c.frame s name idx field write = .ok (found,fld,addr,true) := by
    intro s name idx field i found fld addr write heval run initialized
    rcases facts _ _ _ _ _ _ run with ⟨nameEq,hi,foundEq,hfind,addrEq,hmem⟩
    subst name
    subst found
    subst addr
    obtain ⟨fieldBound,natEq⟩ := bounds i fld hi hmem
    have endBound : b.base.toNat+i*l.stride+fld.offset+fld.ty.bytes ≤ 2^64 := by omega
    cases hev : FragmentV1.eval c.frame s idx with
    | error msg => simp [hev,Bind.bind,Except.bind] at heval
    | ok value =>
      have hn : value.asNat = .ok i := by simpa only [hev,Bind.bind,Except.bind] using heval
      cases write <;>
        simp [accessAddress,h.descriptor,h.layout,h.valid,hfind,hev,hn,hi,nowrap,h.align,endBound,
          h.writable,source,constant,initialized,Option.toExcept,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
  have allowed : ∀ s name i field found fld addr site write,
      recordLookup b l name i field = .ok (found,fld,addr) →
      (write = false → initializedRange s addr fld.ty.bytes = true) →
      AccessAllowed lexerS3 a s ⟨found.region,found.role,write,addr,fld.ty.bytes,site⟩ := by
    intro s name i field found fld addr site write run initialized
    rcases facts _ _ _ _ _ _ run with ⟨nameEq,hi,foundEq,hfind,addrEq,hmem⟩
    subst name
    subst found
    subst addr
    obtain ⟨fieldBound,natEq⟩ := bounds i fld hi hmem
    refine ⟨r,h.member,h.regionName,h.role,h.nowrap,?_,?_,?_⟩
    · rw [h.base,natEq]; omega
    · rw [h.base,h.bytes,natEq]; exact fieldBound
    · cases write
      · intro j hj
        exact List.all_eq_true.mp (initialized rfl) j (List.mem_range.mpr hj)
      · exact ⟨h.regionWritable,h.role ▸ h.notSource,h.role ▸ h.notConstant⟩
  refine ⟨⟨?_,?_,?_⟩,?_,?_⟩
  · intro s name idx field i found fld addr heval run
    exact address _ _ _ _ _ _ _ _ true heval run (by intro impossible; cases impossible)
  · intro s name i field found fld addr site run
    exact allowed _ _ _ _ _ _ _ _ true run (by intro impossible; cases impossible)
  · intro s name i field found fld addr value run typed
    exact store_immutable_of_allowed lexerS3 a s found fld addr value default h.compatible
      (allowed _ _ _ _ _ _ _ _ true run (by intro impossible; cases impossible)) typed
  · intro s name idx field i found fld addr heval run initialized
    exact address _ _ _ _ _ _ _ _ false heval run (fun _ => initialized)
  · intro s name i field found fld addr site run initialized
    exact allowed _ _ _ _ _ _ _ _ false run (fun _ => initialized)

#print axioms recordLookup_sound
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
