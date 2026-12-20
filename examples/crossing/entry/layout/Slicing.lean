-- @ref LLP 0049.017.013.013#one-allocation
namespace Laser.Entry.Serial
open Local Local.Final Batch

-- Host permissions are abstract predicates. Demand restriction to
-- subranges explicitly instead of assuming it from the name.
def Restricts (grant : Nat → Nat → Prop) :=
  ∀ a n b m, grant a n → a ≤ b → b+m ≤ a+n → grant b m

structure Divisible (h : Host) : Prop where
  read : Restricts h.readableStable
  write : Restricts h.exclusiveWritable

def Page.slice (p : Page) (i n : Nat) : Page :=
  ⟨fun b =>
    if b = 0 ∨ b = 2 then BitVec.ofNat 64 (Local.Final.address p.regs b i)
    else if b = 1 ∨ b = 3 then BitVec.ofNat 64 n else p.regs b,
    fun b j => p.mem b (i+j),p.host⟩

def Fits (p : Page) (i n : Nat) :=
  ∀ b, Root b → i+n ≤ (low p.regs (b+1)).toNat

theorem lens {p : Page} {i n : Nat} (room : Fits p i n)
    {b : Nat} (hb : Root b) :
    (low (p.slice i n).regs (b+1)).toNat = n := by
  have lt := (low p.regs (b+1)).isLt
  have cap := room b hb
  have small : n < 2^32 := by omega
  rcases hb with rfl|rfl <;>
    simp [low,Page.slice,Nat.mod_eq_of_lt small]

theorem length {p : Page} {i n : Nat} (room : Fits p i n) :
    (p.slice i n).count = n := by
  have a := lens room (b := 0) (Or.inl rfl)
  have b := lens room (b := 2) (Or.inr rfl)
  unfold Page.count
  rw [a,b]
  simp

theorem subs {a b m n x y u v : Nat} (apart : separate a m b n)
    (l : a ≤ x) (r : b ≤ y) (p : x+u ≤ a+m) (q : y+v ≤ b+n) :
    separate x u y v := by
  unfold separate at *
  omega

theorem divide {p : Page} {i n frame : Nat} {ps : List Param}
    (len : ps.length = 3) (own : Premises p.regs p.mem ps frame p.host)
    (parts : Divisible p.host) (room : Fits p i n) :
    Premises (p.slice i n).regs (p.slice i n).mem ps frame p.host := by
  have start (b) (hb : Root b) :
      ((p.slice i n).regs b).toNat = Local.Final.address p.regs b i := by
    have fits := own.endFits b hb
    have cap := room b hb
    have lt : Local.Final.address p.regs b i < 2^64 := by unfold Local.Final.address at *; omega
    simp [Page.slice,show b=0 ∨ b=2 from hb,Nat.mod_eq_of_lt lt]
  have addr (b j) (hb : Root b) :
      Local.Final.address (p.slice i n).regs b j = Local.Final.address p.regs b (i+j) := by
    unfold Local.Final.address
    rw [start b hb]
    unfold Local.Final.address
    omega
  have left (b) (hb : Root b) :
      (p.regs b).toNat ≤ ((p.slice i n).regs b).toNat := by
    rw [start b hb]
    unfold Local.Final.address
    omega
  have right (b) (hb : Root b) :
      ((p.slice i n).regs b).toNat + extent (p.slice i n).regs b ≤
        (p.regs b).toNat + extent p.regs b := by
    have cap := room b hb
    unfold extent
    rw [start b hb,lens room hb]
    unfold Local.Final.address
    omega
  have same : outPtr (p.slice i n).regs ps = outPtr p.regs ps := by
    unfold outPtr
    rw [len]
    rfl
  refine ⟨?_,?_,own.ordinary,?_,?_,?_,?_,own.frame,?_⟩
  · intro b hb j lt
    rw [addr b j hb]
    rw [lens room hb] at lt
    have cap := room b hb
    exact own.initialized b hb (i+j) (by omega)
  · intro b hb
    rw [addr _ _ hb,lens room hb]
    have fits := own.endFits b hb
    have cap := room b hb
    unfold Local.Final.address at *
    omega
  · intro b hb
    obtain ⟨aligned,read⟩ := own.readable b hb
    refine ⟨?_,parts.read _ _ _ _ read (left b hb) (right b hb)⟩
    rw [start b hb]
    unfold Local.Final.address
    omega
  · intro b hb edit
    exact parts.write _ _ _ _ (own.writable b hb edit) (left b hb) (right b hb)
  · intro edit
    exact subs (own.apart edit) (left 0 (.inl rfl)) (left 2 (.inr rfl))
      (right 0 (.inl rfl)) (right 2 (.inr rfl))
  · rw [same]
    exact own.output
  · rw [same]
    refine ⟨own.isolated.1,?_⟩
    intro b hb
    obtain ⟨a,d⟩ := own.isolated.2 b hb
    exact ⟨subs a (left b hb) (Nat.le_refl _) (right b hb) (Nat.le_refl _),
           subs d (left b hb) (Nat.le_refl _) (right b hb) (Nat.le_refl _)⟩

theorem shifted (p : Page) (i n off k : Nat) :
    cells (p.slice i n).mem off k = cells p.mem (i+off) k := by
  induction k generalizing off with
  | zero => rfl
  | succ k ih =>
    rw [cells,cells,ih,Nat.add_assoc]
    rfl

theorem cutCells (m : Memory) (a n i : Nat) :
    cells m a (i+n) = cells m a i ++ cells m (a+i) n := by
  induction i generalizing a with
  | zero => simp [cells]
  | succ i ih =>
    rw [Nat.succ_add,cells,ih,cells,List.cons_append]
    rw [show a+1+i = a+(i+1) by omega]

def SameOutput (q : Option Network) (p l r : Page) (c : Word) :=
  ∃ d m ms, invoke q p c = some (d,m) ∧
    feed c [(q,l),(q,r)] = some (d,ms) ∧
    cells m 0 p.count = collect [(q,l),(q,r)] ms ∧ p.kept m ∧ frames [(q,l),(q,r)] ms

theorem splitRun {p : Page} {q : Option Network} {f : Action}
    (ok : (low p.regs 1).toNat ≤ (low p.regs 3).toNat)
    (whole : Refines q p f) (each : ∀ i n, Fits p i n → Refines q (p.slice i n) f)
    (i : Nat) (le : i ≤ (low p.regs 1).toNat) (c : Word) :
    SameOutput q p (p.slice 0 i) (p.slice i ((low p.regs 1).toNat-i)) c := by
  let n := (low p.regs 1).toNat-i
  have full : p.count = i+n := by
    unfold Page.count
    rw [ite_eq_right (by omega)]
    omega
  have first : Fits p 0 i := by
    intro b hb
    rcases hb with rfl|rfl <;> simp <;> omega
  have second : Fits p i n := by
    intro b hb
    rcases hb with rfl|rfl <;> simp <;> omega
  have joined : input [(q,p.slice 0 i),(q,p.slice i n)] = cells p.mem 0 p.count := by
    simp only [input,List.append_nil,length first,length second,shifted,full,Nat.add_zero]
    rw [cutCells p.mem 0 n i,Nat.zero_add]
  obtain ⟨d,m,run,one,saved⟩ := whole c
  have both := series (q := q) (f := f) [p.slice 0 i,p.slice i n] c (by
    intro x h
    simp only [List.mem_cons,List.not_mem_nil,or_false] at h
    rcases h with rfl|rfl
    · exact each _ _ first
    · exact each _ _ second)
  change Agrees [(q,p.slice 0 i),(q,p.slice i n)] f c at both
  obtain ⟨e,ms,feedBoth,row,kept⟩ := both
  rw [joined,← one,Prod.mk.injEq] at row
  exact ⟨d,m,ms,run,row.1 ▸ feedBoth,row.2.symm,saved,kept⟩

theorem size (m : Memory) (a n : Nat) : (cells m a n).length = n := by
  induction n generalizing a with
  | zero => rfl
  | succ n ih => simp [cells,ih]

theorem atCell {m v : Memory} {a b n : Nat}
    (same : cells m a n = cells v b n) (root : Nat) (hr : Root root)
    (j : Nat) (lt : j < n) : m root (a+j) = v root (b+j) := by
  induction n generalizing a b j with
  | zero => omega
  | succ n ih =>
    simp only [cells,List.cons.injEq,Prod.mk.injEq] at same
    cases j with
    | zero => rcases hr with rfl|rfl <;> simp [same.1.1,same.1.2]
    | succ j =>
      rw [show a+j.succ = (a+1)+j by omega,show b+j.succ = (b+1)+j by omega]
      exact ih same.2 j (by omega)

-- Apply an edited view to its own interval, keeping the rest of
-- the caller's logical memory. The second edit cannot touch the first.
def splice (old edit : Memory) (offset n : Nat) : Memory :=
  fun b j => if offset ≤ j ∧ j < offset+n then edit b (j-offset) else old b j

theorem joined {p l r : Page} {q : Option Network} {c : Word}
    (same : SameOutput q p l r c) :
    ∃ d m x y, invoke q p c = some (d,m) ∧ feed c [(q,l),(q,r)] = some (d,[x,y]) ∧
      ∀ b, Root b → ∀ j, m b j = splice (splice p.mem x 0 l.count) y l.count r.count b j := by
  obtain ⟨d,m,ms,run,both,eq,kept,rest⟩ := same
  match ms with
  | [] => cases rest
  | [_] => cases rest.2
  | x::y::_::_ => cases rest.2.2
  | [x,y] =>
    simp only [collect,List.append_nil] at eq
    have total := congrArg List.length eq
    simp only [size,List.length_append] at total
    rw [total,cutCells,Nat.zero_add] at eq
    obtain ⟨a,z⟩ := List.append_inj eq (by simp only [size])
    refine ⟨d,m,x,y,run,both,?_⟩
    intro b hb j
    unfold splice
    split
    · have h := atCell z b hb (j-l.count) (by omega)
      rwa [show l.count+(j-l.count) = j by omega,Nat.zero_add] at h
    · split
      · simpa only [Nat.zero_add,Nat.sub_zero] using atCell a b hb j (by omega)
      · exact kept b j (by omega)

end Laser.Entry.Serial
