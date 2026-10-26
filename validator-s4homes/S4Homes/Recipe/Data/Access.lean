import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Buffer

/-!
[observed] Syntax port of `S4Homes/R3/Data/Access.lean` to the atomic recipe builder.

[inferred] Successful source accesses and compiler field selection agree
on the same runtime layout, scalar type, index value, and byte address.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the exact successful source access when executing field recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem fromIR_ok {action : Except String α} {value : α} (h : fromIR action = .ok value) : action = .ok value := by
  cases action <;> simp_all [fromIR, Except.mapError]

theorem access_source {p : Program} {ir : Config} {name field : Name} {index : Expr} {write : Bool}
    {buffer : Buffer} {fld : Field} {addr : Addr}
    (access : accessAddress p ir.frame ir.state name index field write = .ok (buffer, fld, addr, true)) :
    ∃ layout width bits,
      ir.frame.buffer name = .ok buffer ∧ p.layout buffer.layout = .ok layout ∧
      layout.fields.find? (·.name == field) = some fld ∧
      Showcase.FragmentV1.eval ir.frame ir.state index = .ok (.bits width bits) ∧
      addr = BitVec.ofNat 64 (buffer.base.toNat+bits.toNat*layout.stride+fld.offset) := by
  unfold accessAddress at access
  obtain ⟨actual, hb, access⟩ := (bind_ok _ _ _).mp access
  obtain ⟨layout, hl, access⟩ := (bind_ok _ _ _).mp access
  cases valid : layout.valid with
  | false => simp [valid, bind, Except.bind] at access
  | true =>
    simp only [valid, Bool.not_true, Bool.false_eq_true, ite_false] at access
    obtain ⟨actualField, hf, access⟩ := (bind_ok _ _ _).mp access
    obtain ⟨value, hv, access⟩ := (bind_ok _ _ _).mp access
    obtain ⟨number, hn, access⟩ := (bind_ok _ _ _).mp access
    cases value with
    | bool b | lane128 b => cases hn
    | bits width bits =>
      have numberEq : bits.toNat = number := Except.ok.inj hn
      subst number
      have tuple := Except.ok.inj access
      have bufferEq : actual = buffer := congrArg Prod.fst tuple
      have fieldEq : actualField = fld := congrArg (fun t => t.2.1) tuple
      have addrEq : BitVec.ofNat 64 (actual.base.toNat+bits.toNat*layout.stride+actualField.offset) = addr :=
        congrArg (fun t => t.2.2.1) tuple
      subst actual
      subst actualField
      have found : layout.fields.find? (·.name == field) = some fld := by
        cases selected : layout.fields.find? (·.name == field) with
        | none => simp [selected, Option.toExcept] at hf
        | some other =>
          have same : other = fld := by simpa [selected, Option.toExcept] using hf
          exact congrArg some same
      exact ⟨layout, width, bits, hb, hl, found, hv, addrEq.symm⟩

theorem fieldLayout_source {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (ctx : Context) (context : ContextAt atomicWide p image ir ctx) (data : DataRel p image a ir s)
    (name field : Name) (index : Expr) (write : Bool) (buffer : Buffer) (fld : Field) (addr : Addr)
    (nonprivate : name ≠ p.entry.frameArea)
    (access : accessAddress p ir.frame ir.state name index field write = .ok (buffer, fld, addr, true))
    (layout : Layout) (selectedField : Field)
    (selected : fieldLayout ctx name field = .ok (layout, selectedField)) :
    selectedField = fld ∧ ∃ width bits,
      ir.frame.buffer name = .ok buffer ∧
      Showcase.FragmentV1.eval ir.frame ir.state index = .ok (.bits width bits) ∧
      addr = buffer.base+valueBits (.bits width bits)*BitVec.ofNat 64 layout.stride+BitVec.ofNat 64 fld.offset := by
  obtain ⟨sourceLayout, width, bits, hb, hl, hf, hv, address⟩ := access_source access
  unfold fieldLayout at selected
  obtain ⟨declared, hd, selected⟩ := (bind_ok _ _ _).mp selected
  obtain ⟨actualLayout, hal, selected⟩ := (bind_ok _ _ _).mp selected
  obtain ⟨actualField, haf, selected⟩ := (bind_ok _ _ _).mp selected
  have tuple := Except.ok.inj selected
  have layoutEq : actualLayout = layout := congrArg Prod.fst tuple
  have fieldEq : actualField = selectedField := congrArg Prod.snd tuple
  subst actualLayout
  subst actualField
  have bufferLayout := buffer_layout static ctx context data name buffer declared hb nonprivate (fromIR_ok hd)
  have sameLayout : sourceLayout = layout := Except.ok.inj (hl.symm.trans (by simpa only [context.2.1, bufferLayout] using fromIR_ok hal))
  subst sourceLayout
  have selectedLookup : layout.fields.find? (·.name == field) = some selectedField := by
    unfold requireSome at haf
    cases found : layout.fields.find? (·.name == field) with
    | none => simp [found] at haf
    | some actual =>
      have same : actual = selectedField := by simpa [found] using haf
      exact congrArg some same
  have sameField : selectedField = fld := Option.some.inj (selectedLookup.symm.trans hf)
  refine ⟨sameField, width, bits, hb, hv, ?_⟩
  rw [address]
  simp only [BitVec.ofNat_add, BitVec.ofNat_mul, BitVec.ofNat_toNat]
  rfl

#print axioms fieldLayout_source
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
