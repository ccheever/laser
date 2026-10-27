import Layout.AddressMemory
import Std.Tactic.BVDecide

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] prove the address-use rules against actual Arm64 execution.
namespace Layout.AddressUse
open Validator Arm64

variable {resume : Addr → Addr → Prop} {p : MemoryPolicy}
  {e : Env} {s t : Arm64.State}

theorem save_link_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (off : Addr) (frameData : tag e 6 = .data) (linkTyped : tag e 30 = .link)
    (member : s.readX 6 + off ∈ p.slots) :
    Related resume p.oldPool p.newPool (p.Rel resume) e
      (exec (.memory false .x 30 6 (.offset off)) s)
      (exec (.memory false .x 30 6 (.offset off)) t) := by
  have frameEq := h.read_data 6 frameData
  have links := h.read_kind 30 (by decide)
  rw [linkTyped] at links
  have equation (u : Arm64.State) : exec (.memory false .x 30 6 (.offset off)) u =
      {u with mem := u.mem.writeLE (u.readX 6+off) 8 (u.readX 30), pc := u.pc+4} := by
    simp [Lower.exec_memory, execMemory, address, writeback, Size.bytes, State.readX]
  rw [equation s, equation t]
  refine ⟨h.regs, h.sp, h.flags, h.vectors, ?_⟩
  rw [← frameEq]
  exact p.save resume _ _ h.mem _ member _ _ links

theorem restore_link_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (off : Addr) (frameData : tag e 6 = .data) (member : s.readX 6+off ∈ p.slots) :
    Related resume p.oldPool p.newPool (p.Rel resume) (set e 30 .link)
      (exec (.memory true .x 30 6 (.offset off)) s)
      (exec (.memory true .x 30 6 (.offset off)) t) := by
  have frameEq := h.read_data 6 frameData
  change Related _ _ _ _ (set e 30 .link)
    {s.writeX 30 (s.mem.readLE (s.readX 6+off) 8) with pc := s.pc+4}
    {t.writeX 30 (t.mem.readLE (t.readX 6+off) 8) with pc := t.pc+4}
  have values := h.mem.2.1 _ member
  rw [frameEq] at values
  rw [frameEq]
  exact (h.write_kind 30 (by decide) .link _ _ values).pc _ _

theorem data_load_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (size : Size) (rt rn : Reg) (off : Addr) (baseData : tag e rn = .data)
    (inside : ∀ k, k < size.bytes → p.keep (s.readX rn true+off+BitVec.ofNat 64 k)) :
    Related resume p.oldPool p.newPool (p.Rel resume)
      (if size == .q then e else set e rt .data)
      (exec (.memory true size rt rn (.offset off)) s)
      (exec (.memory true size rt rn (.offset off)) t) := by
  have addrEq := h.read_data rn baseData true
  have bytes := p.load resume _ _ h.mem (s.readX rn true+off) size.bytes inside
  rw [addrEq] at bytes
  simp only [Lower.exec_memory, execMemory, address, writeback, ite_true]
  rw [addrEq]
  split
  · rename_i isVector
    have sizeEq : size = .q := by cases size <;> simp_all
    subst size
    change s.mem.readLE _ 16 = t.mem.readLE _ 16 at bytes
    rw [bytes]
    exact (h.write_vector _ _).pc _ _
  · rw [bytes]
    exact (h.write_data _ _).pc _ _

theorem data_store_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (size : Size) (rt rn : Reg) (off : Addr) (baseData : tag e rn = .data)
    (storedData : size ≠ .q → tag e rt = .data)
    (outside : p.StoreOutside (s.readX rn true+off) size.bytes) :
    Related resume p.oldPool p.newPool (p.Rel resume) e
      (exec (.memory false size rt rn (.offset off)) s)
      (exec (.memory false size rt rn (.offset off)) t) := by
  have addrEq := h.read_data rn baseData true
  have values : (if size == .q then s.readV rt else (s.readX rt).setWidth 128) =
      (if size == .q then t.readV rt else (t.readX rt).setWidth 128) := by
    by_cases isVector : size = .q
    · subst size; simp [h.read_vector rt]
    · have valEq := h.read_data rt (storedData isVector)
      cases size <;> simp_all
  simp only [Lower.exec_memory, execMemory, address, writeback, Bool.false_eq_true, ite_false]
  refine ⟨h.regs, h.sp, h.flags, h.vectors, ?_⟩
  rw [← addrEq, ← values]
  exact p.store resume _ _ h.mem _ _ _ outside

theorem pool_translate (oldPool newPool a b off : Addr) (offset : Nat)
    (related : value resume oldPool newPool .pool a b)
    (oldAddress : a+off = oldPool+BitVec.ofNat 64 offset) :
    b+off = newPool+BitVec.ofNat 64 offset := by
  obtain ⟨delta, rfl, rfl⟩ := related
  rw [BitVec.add_assoc] at oldAddress ⊢
  rw [(BitVec.add_right_inj oldPool).mp oldAddress]

theorem pool_load_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (size : Size) (rt rn : Reg) (valid : rn.toNat < 31) (off : Addr)
    (typed : tag e rn = .pool) (offset : Nat)
    (oldAddress : s.readX rn+off = p.oldPool+BitVec.ofNat 64 offset)
    (inside : offset+size.bytes ≤ p.poolBytes) :
    Related resume p.oldPool p.newPool (p.Rel resume)
      (if size == .q then e else set e rt .data)
      (exec (.memory true size rt rn (.offset off)) s)
      (exec (.memory true size rt rn (.offset off)) t) := by
  have pointers := h.read_kind rn valid
  rw [typed] at pointers
  have newAddress := pool_translate _ _ _ _ off offset pointers oldAddress
  have spRead (u : Arm64.State) : u.readX rn true = u.readX rn := by
    simp [State.readX, valid]
  have bytes := p.pool_load resume _ _ h.mem offset size.bytes inside
  simp only [Lower.exec_memory, execMemory, address, writeback, ite_true, spRead]
  rw [oldAddress, newAddress]
  split
  · rename_i isVector
    have sizeEq : size = .q := by cases size <;> simp_all
    subst size
    change s.mem.readLE _ 16 = t.mem.readLE _ 16 at bytes
    rw [bytes]
    exact (h.write_vector _ _).pc _ _
  · rw [bytes]
    exact (h.write_data _ _).pc _ _

theorem adr_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (rd : Reg) (valid : rd.toNat < 31) (off off' : Addr)
    (addresses : value resume p.oldPool p.newPool .pool (s.pc+off) (t.pc+off')) :
    Related resume p.oldPool p.newPool (p.Rel resume) (set e rd .pool)
      (exec (.adr false rd off) s) (exec (.adr false rd off') t) :=
  (h.write_kind rd valid .pool _ _ addresses).pc _ _

theorem literal_load_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (vector : Bool) (rt : Reg) (off off' : Addr) (offset : Nat)
    (oldAddress : s.pc+off = p.oldPool+BitVec.ofNat 64 offset)
    (newAddress : t.pc+off' = p.newPool+BitVec.ofNat 64 offset)
    (inside : offset+(if vector then 16 else 8) ≤ p.poolBytes) :
    Related resume p.oldPool p.newPool (p.Rel resume) (if vector then e else set e rt .data)
      (exec (.literal vector rt off) s) (exec (.literal vector rt off') t) := by
  have bytes := p.pool_load resume _ _ h.mem offset (if vector then 16 else 8) inside
  simp only [Lower.exec_literal, execLiteral, oldAddress, newAddress]
  cases vector <;> simp only [Bool.false_eq_true, ite_false, ite_true] at bytes ⊢
  · change s.mem.readLE _ 8 = t.mem.readLE _ 8 at bytes
    rw [bytes]
    exact (h.write_data _ _).pc _ _
  · change s.mem.readLE _ 16 = t.mem.readLE _ 16 at bytes
    rw [bytes]
    exact (h.write_vector _ _).pc _ _

theorem addWithCarry_zero (a b : Addr) : (addWithCarry a b false).1 = a+b := by
  simp only [addWithCarry]
  bv_decide

set_option backward.isDefEq.respectTransparency false in
theorem exec_pool_add (s : Arm64.State) (rd rn rm : Reg) :
    exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s =
      {s.writeX rd (s.readX rn+s.readX rm) with pc := s.pc+4} := by
  simp [Lower.exec_add, execAdd, operand, shift, State.read, State.write,
    Width.bits, addWithCarry_zero, BitVec.shiftLeft_zero]

theorem pool_add_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (rd rn rm : Reg) (validDst : rd.toNat < 31) (validBase : rn.toNat < 31)
    (poolTyped : tag e rn = .pool) (indexData : tag e rm = .data) :
    Related resume p.oldPool p.newPool (p.Rel resume) (set e rd .pool)
      (exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s)
      (exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) t) := by
  have pointers := h.read_kind rn validBase
  rw [poolTyped] at pointers
  obtain ⟨offset, oldEq, newEq⟩ := pointers
  have indexEq := h.read_data rm indexData
  rw [exec_pool_add, exec_pool_add, indexEq]
  apply Related.pc
  apply h.write_kind rd validDst .pool
  exact ⟨offset+t.readX rm, by rw [oldEq, BitVec.add_assoc], by rw [newEq, BitVec.add_assoc]⟩

theorem call_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (off off' : Addr) (continuations : resume (s.pc+4) (t.pc+4)) :
    Related resume p.oldPool p.newPool (p.Rel resume) (set e 30 .link)
      (exec (.branch true off) s) (exec (.branch true off') t) :=
  (h.write_kind 30 (by decide) .link _ _ continuations).pc _ _

theorem return_sound (h : Related resume p.oldPool p.newPool (p.Rel resume) e s t)
    (typed : tag e 30 = .link) :
    Related resume p.oldPool p.newPool (p.Rel resume) e
      (exec (.branchReg 30 true) s) (exec (.branchReg 30 true) t) ∧
    resume (exec (.branchReg 30 true) s).pc (exec (.branchReg 30 true) t).pc := by
  refine ⟨h.pc _ _, ?_⟩
  have links := h.read_kind 30 (by decide)
  rw [typed] at links
  exact links

end Layout.AddressUse
