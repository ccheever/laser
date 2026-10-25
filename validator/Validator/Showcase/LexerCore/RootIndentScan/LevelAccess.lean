import Validator.Showcase.LexerCore.RootIndentScan.Descriptors
import Validator.Showcase.LexerCore.Rules.Atomic
import Validator.Showcase.FragmentV1Rules.StoreMemory

/-!
[inferred] Shared initialized-read and writable-field certificates for both
nine-byte Level partitions. Seven padding bytes are never accessed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded scratch field accesses and immutable input preservation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic

inductive LevelField where
  | indent | attributes
  deriving DecidableEq

def LevelField.field : LevelField → Field
  | .indent => ⟨"indent",0,.int .w64 .unsigned .size⟩
  | .attributes => ⟨"attributes",8,.bool⟩

 theorem LevelField.bounds (field : LevelField) :
    1 ≤ field.field.ty.bytes ∧ field.field.offset+field.field.ty.bytes ≤ 9 := by
  cases field <;> decide

 theorem level_layout : lexerS3.layout "Level" = .ok levelLayout := rfl

 theorem level_field (field : LevelField) :
    levelLayout.fields.find? (·.name == field.field.name) = some field.field := by
  cases field <;> rfl

 def levelAddress (r : Region) (i : Nat) (field : LevelField) : Addr :=
  BitVec.ofNat 64 (r.base.toNat+i*16+field.field.offset)

 theorem level_address_safe (a : EntryInput) (f : Frame) (s : State) (name : Name)
    (r : Region) (field : LevelField) (idx : Expr) (i : Nat) (write : Bool) (site : Site)
    (buffer : f.buffer name = .ok ⟨name,r.name,r.role,r.base,5793,"Level",true⟩)
    (bytes : r.bytes = 5793*16) (nowrap : r.NoWrap) (alignment : r.base.toNat % 8 = 0)
    (region : r ∈ entryRegions lexerS3 a) (writable : r.writable = true)
    (notSource : r.role ≠ .source) (notConstant : r.role ≠ .constant)
    (index : (eval f s idx >>= Value.asNat) = .ok i) (inside : i < 5793)
    (initialized : write = false → ∀ j, j < field.field.ty.bytes →
      s.initialized (levelAddress r i field + BitVec.ofNat 64 j) = true) :
    accessAddress lexerS3 f s name idx field.field.name write =
      .ok (⟨name,r.name,r.role,r.base,5793,"Level",true⟩,field.field,levelAddress r i field,true) ∧
    AccessAllowed lexerS3 a s ⟨r.name,r.role,write,levelAddress r i field,field.field.ty.bytes,site⟩ := by
  have fieldBound := field.bounds
  have extent : r.base.toNat+5793*16 ≤ 2^64 := by simpa only [Region.NoWrap,bytes] using nowrap
  have offset : r.base.toNat+i*16+field.field.offset+field.field.ty.bytes ≤ r.base.toNat+r.bytes := by omega
  have addressBound : r.base.toNat+i*16+field.field.offset < 2^64 := by omega
  have addressNat : (levelAddress r i field).toNat = r.base.toNat+i*16+field.field.offset := by
    exact Nat.mod_eq_of_lt addressBound
  have permission : (if write then true && r.role != .source && r.role != .constant
      else initializedRange s (levelAddress r i field) field.field.ty.bytes) = true := by
    cases write with
    | false =>
      apply List.all_eq_true.mpr
      intro j member
      exact initialized rfl j (List.mem_range.mp member)
    | true =>
      cases role : r.role <;> simp_all <;> decide
  constructor
  · obtain ⟨vi,hvi,hni⟩ := bind_ok.mp index
    simp only [accessAddress,buffer,level_layout,level_field,
      show levelLayout.valid = true from rfl,Bind.bind,Except.bind,Bool.not_true,↓reduceIte,
      Option.toExcept,Pure.pure,Except.pure,hvi,hni]
    change (Except.ok (⟨name,r.name,r.role,r.base,5793,"Level",true⟩,field.field,levelAddress r i field,
      (decide (i < 5793) && decide (r.base.toNat+5793*16 ≤ 2^64) &&
        (r.base.toNat % 8 == 0) &&
        decide (r.base.toNat+i*16+field.field.offset+field.field.ty.bytes ≤ 2^64) && _)) :
      EvalM (Buffer × Field × Addr × Bool)) = _
    simp only [inside,extent,alignment,decide_true,Bool.true_and,beq_self_eq_true,permission,
      show r.base.toNat+i*16+field.field.offset+field.field.ty.bytes ≤ 2^64 from by omega]
    exact congrArg (fun flag => (Except.ok
      (⟨name,r.name,r.role,r.base,5793,"Level",true⟩,field.field,levelAddress r i field,flag) :
        EvalM (Buffer × Field × Addr × Bool))) permission
  · refine ⟨r,region,rfl,rfl,nowrap,?_,?_,?_⟩
    · change r.base.toNat ≤ (levelAddress r i field).toNat
      rw [addressNat]; omega
    · change (levelAddress r i field).toNat+field.field.ty.bytes ≤ r.base.toNat+r.bytes
      rw [addressNat]; exact offset
    · cases write
      · exact initialized rfl
      · exact ⟨writable,notSource,notConstant⟩

 theorem initialized_level_field (c : Config) (base : Addr) (i count : Nat)
    (field : LevelField) (levelPrefix : LevelPrefix c base count) (inside : i < count) :
    ∀ j, j < field.field.ty.bytes →
      c.state.initialized (base + BitVec.ofNat 64 (16*i+field.field.offset) + BitVec.ofNat 64 j) = true := by
  intro j bound
  have initialized := levelPrefix i inside (field.field.offset+j) (by have := field.bounds; omega)
  simpa only [BitVec.add_assoc,← BitVec.ofNat_add,Nat.add_assoc] using initialized

#print axioms level_address_safe
#print axioms initialized_level_field
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
