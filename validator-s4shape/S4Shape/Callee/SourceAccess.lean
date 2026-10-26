import S4Shape.Callee.SourceAuthority

-- @ref LLP 0002.003#118-s4-the-route — successful source access checks imply exact entry-region permission even without logging an event.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem ty_bytes_positive (ty : Ty) : 0 < ty.bytes := by
  cases ty with
  | bool => decide
  | int w s k => cases w <;> simp [Ty.bytes,Width.bits]
  | lane128 => decide

theorem accessAddress_allowed
    (authorities : ∀ b, f.buffer buffer = .ok b → BufferAuthority p a b)
    (address : accessAddress p f s buffer expr field write = .ok (b,fld,addr,true)) :
    f.buffer buffer = .ok b ∧ AccessAllowed p a s ⟨b.region,b.role,write,addr,fld.ty.bytes,site⟩ := by
  unfold accessAddress at address
  obtain ⟨actual,descriptor,address⟩ := bind_ok.mp address
  obtain ⟨layout,selected,address⟩ := bind_ok.mp address
  cases valid : layout.valid with
  | false => simp only [valid,Bool.not_false,ite_true] at address; cases address
  | true =>
    simp only [valid,Bool.not_true,Bool.false_eq_true,ite_false] at address
    obtain ⟨actualField,fieldLookup,address⟩ := bind_ok.mp address
    obtain ⟨value,evaluated,address⟩ := bind_ok.mp address
    obtain ⟨index,offset,address⟩ := bind_ok.mp address
    simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at address
    obtain ⟨rfl,rfl,rfl,checked⟩ := address
    have fieldMember : actualField ∈ layout.fields := by
      cases found : layout.fields.find? (·.name == field) with
      | none => simp only [found,Option.toExcept] at fieldLookup; cases fieldLookup
      | some selectedField =>
        have eq : selectedField = actualField := by simpa only [found,Option.toExcept,Except.ok.injEq] using fieldLookup
        exact eq ▸ List.mem_of_find?_eq_some found
    have fieldBounds : actualField.offset + actualField.ty.bytes ≤ layout.stride := by
      simp only [Layout.valid,Bool.and_eq_true,decide_eq_true_eq] at valid
      have good := List.all_eq_true.mp valid.1.1.2 actualField fieldMember
      exact of_decide_eq_true (Bool.and_eq_true_iff.mp good).2
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    obtain ⟨⟨⟨⟨indexBound,descriptorWrap⟩,alignment⟩,addressWrap⟩,permitted⟩ := checked
    have addressSmall : actual.base.toNat + index*layout.stride + actualField.offset < 2^64 := by
      have positive := ty_bytes_positive actualField.ty
      omega
    have addressNat : (BitVec.ofNat 64 (actual.base.toNat+index*layout.stride+actualField.offset)).toNat =
        actual.base.toNat+index*layout.stride+actualField.offset := Nat.mod_eq_of_lt addressSmall
    have mulBound : index*layout.stride+layout.stride ≤ actual.length*layout.stride := by
      have bound := Nat.mul_le_mul_right layout.stride (show index+1 ≤ actual.length by omega)
      simpa only [Nat.add_mul,Nat.one_mul] using bound
    obtain ⟨r,member,named,role,base,bytes,mode,nowrap⟩ := authorities actual descriptor layout selected
    refine ⟨descriptor,r,member,named,role,nowrap,?_,?_,?_⟩
    · simp only [base,addressNat]
      omega
    · simp only [base,bytes,addressNat]
      omega
    · cases write with
      | false =>
        simp only [Bool.false_eq_true,ite_false] at permitted ⊢
        intro j bound
        exact List.all_eq_true.mp permitted j (List.mem_range.mpr bound)
      | true =>
        simp only [ite_true,Bool.and_eq_true] at permitted ⊢
        refine ⟨mode permitted.1.1,?_,?_⟩
        · intro eq
          have h := permitted.1.2
          rw [← role,eq] at h
          cases h
        · intro eq
          have h := permitted.2
          rw [← role,eq] at h
          cases h

theorem laneAddress_allowed
    (authorities : ∀ b, f.buffer buffer = .ok b → BufferAuthority p a b)
    (address : laneAddress p f s buffer expr write = .ok (b,addr,true)) :
    f.buffer buffer = .ok b ∧ AccessAllowed p a s ⟨b.region,b.role,write,addr,16,site⟩ := by
  unfold laneAddress at address
  obtain ⟨actual,descriptor,address⟩ := bind_ok.mp address
  obtain ⟨layout,selected,address⟩ := bind_ok.mp address
  cases valid : layout.valid with
  | false => simp only [valid,Bool.not_false,ite_true] at address; cases address
  | true =>
    simp only [valid,Bool.not_true,Bool.false_eq_true,ite_false] at address
    obtain ⟨value,evaluated,address⟩ := bind_ok.mp address
    obtain ⟨index,offset,address⟩ := bind_ok.mp address
    simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at address
    obtain ⟨rfl,rfl,checked⟩ := address
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    obtain ⟨⟨⟨⟨indexBound,descriptorWrap⟩,addressWrap⟩,alignment⟩,permitted⟩ := checked
    have addressSmall : actual.base.toNat + index < 2^64 := by omega
    have addressNat : (BitVec.ofNat 64 (actual.base.toNat+index)).toNat = actual.base.toNat+index :=
      Nat.mod_eq_of_lt addressSmall
    obtain ⟨r,member,named,role,base,bytes,mode,nowrap⟩ := authorities actual descriptor layout selected
    refine ⟨descriptor,r,member,named,role,nowrap,?_,?_,?_⟩
    · simp only [base,addressNat]; omega
    · simp only [base,bytes,addressNat]; omega
    · cases write with
      | false =>
        simp only [Bool.false_eq_true,ite_false] at permitted ⊢
        intro j bound
        exact List.all_eq_true.mp permitted j (List.mem_range.mpr bound)
      | true =>
        simp only [ite_true,Bool.and_eq_true] at permitted ⊢
        refine ⟨mode permitted.1.1,?_,?_⟩
        · intro eq
          have h := permitted.1.2
          rw [← role,eq] at h
          cases h
        · intro eq
          have h := permitted.2
          rw [← role,eq] at h
          cases h

#print axioms accessAddress_allowed
#print axioms laneAddress_allowed
end S4Shape.Callee
