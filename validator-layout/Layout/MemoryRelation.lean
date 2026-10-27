import Validator.Lower.FragmentV1.Calls

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] compare public bytes while permitting relocated links in private cells.
namespace Layout.MemoryRelation
open Validator Arm64
open Lower.FragmentV1
set_option backward.isDefEq.respectTransparency false

def AgreeOn (keep : Addr → Prop) (old new : Mem) : Prop :=
  ∀ addr, keep addr → old addr = new addr

theorem read_eq (keep : Addr → Prop) (old new : Mem) (a : Addr) (n : Nat)
    (agree : AgreeOn keep old new)
    (inside : ∀ k, k < n → keep (a+BitVec.ofNat 64 k)) :
    old.readLE a n = new.readLE a n :=
  Lower.readLE_congr old new a n (fun k hk => agree _ (inside k hk))

/-- Equal-value stores at the same address preserve all observed bytes, even
when the unobserved bytes in the two memories differ. -/
theorem store_equal (keep : Addr → Prop) (old new : Mem) (a : Addr)
    (n : Nat) (value : BitVec (8*n)) (agree : AgreeOn keep old new) :
    AgreeOn keep (old.writeLE a n value) (new.writeLE a n value) := by
  induction n generalizing old new a with
  | zero => exact agree
  | succ n ih =>
    unfold Mem.writeLE
    apply ih
    intro addr kept
    by_cases eq : addr = a
    · simp [eq]
    · simp [eq,agree addr kept]

/-- The two links may contain different numeric addresses. Correctness requires
a resumption relation, not byte equality in their saved private slots. -/
theorem saved_links_related (resume : Addr → Addr → Prop) (s t : Arm64.State)
    (off : Addr) (links : resume (s.x 30) (t.x 30)) :
    resume
      ((exec (.memory false .x 30 6 (.offset off)) s).mem.readLE (s.x 6+off) 8)
      ((exec (.memory false .x 30 6 (.offset off)) t).mem.readLE (t.x 6+off) 8) := by
  have hs : (exec (.memory false .x 30 6 (.offset off)) s).mem =
      s.mem.writeLE (s.x 6+off) 8 (s.x 30) := by
    simp [Lower.exec_memory,execMemory,address,writeback,Size.bytes,State.readX]
  have ht : (exec (.memory false .x 30 6 (.offset off)) t).mem =
      t.mem.writeLE (t.x 6+off) 8 (t.x 30) := by
    simp [Lower.exec_memory,execMemory,address,writeback,Size.bytes,State.readX]
  rw [hs,ht,readLE_writeLE _ _ 8 _ (by decide),readLE_writeLE _ _ 8 _ (by decide)]
  exact links

theorem restored_links_related (resume : Addr → Addr → Prop) (s t : Arm64.State)
    (off : Addr) (slots : resume (s.mem.readLE (s.x 6+off) 8) (t.mem.readLE (t.x 6+off) 8)) :
    resume
      ((exec (.memory true .x 30 6 (.offset off)) s).x 30)
      ((exec (.memory true .x 30 6 (.offset off)) t).x 30) := by
  exact slots

/-- One equal-sized pool translated by a uniform byte delta. Use offsets, not
the raw equality of pointer registers, to relate its addresses. -/
def PoolAddress (oldBase newBase : Addr) (offset : Addr) (a b : Addr) : Prop :=
  a = oldBase+offset ∧ b = newBase+offset

theorem pool_add (oldBase newBase offset a b index : Addr)
    (related : PoolAddress oldBase newBase offset a b) :
    PoolAddress oldBase newBase (offset+index) (a+index) (b+index) := by
  obtain ⟨rfl,rfl⟩ := related
  exact ⟨BitVec.add_assoc _ _ _,BitVec.add_assoc _ _ _⟩

/-- A pool load reads equal values if the corresponding byte windows agree.
Proving those windows remain protected from every store is a separate invariant. -/
theorem pool_read (old new : Mem) (a b : Addr) (n : Nat)
    (bytes : ∀ k, k < n → old (a+BitVec.ofNat 64 k) = new (b+BitVec.ofNat 64 k)) :
    old.readLE a n = new.readLE b n := by
  induction n generalizing a b with
  | zero => rfl
  | succ n ih =>
    simp only [Mem.readLE]
    have head : old a = new b := by simpa using bytes 0 (by omega)
    rw [head,ih]
    intro k hk
    simpa [Nat.add_comm k 1,BitVec.ofNat_add,BitVec.add_assoc]
      using bytes (k+1) (by omega)

end Layout.MemoryRelation
