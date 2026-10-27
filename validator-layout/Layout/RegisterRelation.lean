import Layout.MemoryRelation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] opaque links and translated pool pointers cannot be equated as scalar data.
namespace Layout.AddressUse
open Validator Arm64

inductive Kind where
  | data | link | pool | dead
  deriving Repr, BEq, DecidableEq, ReflBEq, LawfulBEq, Inhabited

abbrev Env := Fin 31 → Kind

def value (resume : Addr → Addr → Prop) (oldPool newPool : Addr) : Kind → Addr → Addr → Prop
  | .data, a, b => a = b
  | .link, a, b => resume a b
  | .pool, a, b => ∃ offset, a = oldPool+offset ∧ b = newPool+offset
  | .dead, _, _ => True

def tag (e : Env) (r : Reg) : Kind :=
  if h : r.toNat < 31 then e ⟨r.toNat, h⟩ else .data

def set (e : Env) (r : Reg) (k : Kind) : Env :=
  fun i => if i.val = r.toNat then k else e i

/-- Memory is a parameter so pure instructions work with public-byte agreement,
private link cells, and protected relocated pools, rather than equal code bytes. -/
structure Related (resume : Addr → Addr → Prop) (oldPool newPool : Addr)
    (memory : Mem → Mem → Prop) (e : Env) (s t : Arm64.State) : Prop where
  regs : ∀ r, value resume oldPool newPool (e r) (s.x r) (t.x r)
  sp : s.sp = t.sp
  flags : s.flags = t.flags
  vectors : s.v = t.v
  mem : memory s.mem t.mem

variable {resume : Addr → Addr → Prop} {oldPool newPool : Addr}
  {memory : Mem → Mem → Prop} {e : Env} {s t : Arm64.State}

theorem Related.read_data (h : Related resume oldPool newPool memory e s t)
    (r : Reg) (typed : tag e r = .data) (sp : Bool := false) :
    s.readX r sp = t.readX r sp := by
  by_cases valid : r.toNat < 31
  · simp only [tag, valid, dite_true] at typed
    simpa only [State.readX, valid, dite_true, value, typed] using h.regs ⟨r.toNat, valid⟩
  · simp [State.readX, valid, h.sp]

theorem Related.read_width (h : Related resume oldPool newPool memory e s t)
    (r : Reg) (typed : tag e r = .data) (w : Width) (sp : Bool := false) :
    s.read w r sp = t.read w r sp := by
  unfold State.read
  rw [h.read_data r typed sp]

theorem Related.read_kind (h : Related resume oldPool newPool memory e s t)
    (r : Reg) (valid : r.toNat < 31) :
    value resume oldPool newPool (tag e r) (s.readX r) (t.readX r) := by
  simpa only [State.readX, tag, valid, dite_true] using h.regs ⟨r.toNat, valid⟩

theorem Related.pc (h : Related resume oldPool newPool memory e s t) (a b : Addr) :
    Related resume oldPool newPool memory e {s with pc := a} {t with pc := b} :=
  ⟨h.regs, h.sp, h.flags, h.vectors, h.mem⟩

theorem Related.withFlags (h : Related resume oldPool newPool memory e s t) (f : Flags) :
    Related resume oldPool newPool memory e {s with flags := f} {t with flags := f} :=
  ⟨h.regs, h.sp, rfl, h.vectors, h.mem⟩

theorem Related.write_data (h : Related resume oldPool newPool memory e s t)
    (r : Reg) (v : Addr) (sp : Bool := false) :
    Related resume oldPool newPool memory (set e r .data)
      (s.writeX r v sp) (t.writeX r v sp) := by
  unfold State.writeX
  split
  · refine ⟨?_, h.sp, h.flags, h.vectors, h.mem⟩
    intro i
    by_cases eq : i.val = r.toNat
    · simp [set, eq, value]
    · simpa [set, eq] using h.regs i
  · split
    · refine ⟨?_, rfl, h.flags, h.vectors, h.mem⟩
      intro i
      have neq : i.val ≠ r.toNat := by have := i.isLt; omega
      simpa [set, neq] using h.regs i
    · refine ⟨?_, h.sp, h.flags, h.vectors, h.mem⟩
      intro i
      have neq : i.val ≠ r.toNat := by have := i.isLt; omega
      simpa [set, neq] using h.regs i

theorem Related.write_kind (h : Related resume oldPool newPool memory e s t)
    (r : Reg) (valid : r.toNat < 31) (k : Kind) (a b : Addr)
    (values : value resume oldPool newPool k a b) :
    Related resume oldPool newPool memory (set e r k) (s.writeX r a) (t.writeX r b) := by
  simp only [State.writeX, valid, dite_true]
  refine ⟨?_, h.sp, h.flags, h.vectors, h.mem⟩
  intro i
  by_cases eq : i.val = r.toNat
  · simpa [set, eq] using values
  · simpa [set, eq] using h.regs i

theorem Related.write_width (h : Related resume oldPool newPool memory e s t)
    (r : Reg) (w : Width) (v : BitVec w.bits) (sp : Bool := false) :
    Related resume oldPool newPool memory (set e r .data)
      (s.write w r v sp) (t.write w r v sp) := h.write_data r (v.setWidth 64) sp

theorem Related.write_vector (h : Related resume oldPool newPool memory e s t)
    (r : Reg) (v : BitVec 128) :
    Related resume oldPool newPool memory e (s.writeV r v) (t.writeV r v) := by
  refine ⟨h.regs, h.sp, h.flags, ?_, h.mem⟩
  simp only [State.writeV]
  rw [h.vectors]

theorem Related.read_vector (h : Related resume oldPool newPool memory e s t) (r : Reg) :
    s.readV r = t.readV r := congrFun h.vectors _

end Layout.AddressUse
