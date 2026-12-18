-- @ref LLP 0049.017.010.001#revision-for-storage-identity
import Widths
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

def desc (w : Fin 256) :=
  layout[2*w.val]?.getD 0 + 256 * layout[2*w.val+1]?.getD 0
def width (w : Fin 256) := desc w &&& 15

-- The reference table comes from Rust layout.rs. Check the complete
-- two-byte table independently of which fields this application uses.
theorem tables : table0_7 = layout := by rfl
def agrees : List Nat → List Nat → Bool
  | [],[] => true
  | a::b::xs,k::ks => (k == ((a + 256*b) &&& 15)) && agrees xs ks
  | _,_ => false

theorem widths : agrees layout.toList table2_7.toList = true := by decide +kernel
theorem size : table2_7.size = 256 := by rfl

theorem pair (i : Nat) (xs ks : List Nat) (ok : agrees xs ks = true)
    (bound : i < ks.length) :
    ∃ a b, xs[2*i]? = some a ∧ xs[2*i+1]? = some b ∧
      ks[i]? = some ((a + 256*b) &&& 15) := by
  induction i generalizing xs ks with
  | zero =>
    match xs, ks with
    | _,[] => simp at bound
    | [],_::_ | [_],_::_ => simp [agrees] at ok
    | a::b::_,k::_ => exact ⟨a,b,rfl,rfl,congrArg some (beq_iff_eq.mp (Bool.and_eq_true_iff.mp ok).1)⟩
  | succ j ih =>
    match xs, ks with
    | _,[] => simp at bound
    | [],_::_ | [_],_::_ => simp [agrees] at ok
    | a::b::ys,k::zs =>
      have p := ih ys zs (Bool.and_eq_true_iff.mp ok).2 (Nat.lt_of_succ_lt_succ bound)
      rw [Nat.mul_succ]
      exact p

theorem lookup : ∀ w : Fin 256,
    (do let i := (w.val*2)%limit
        return (← table0_7[i]?) + 256*(← table0_7[i+1]?)) = some (desc w) ∧
    table2_7[w.val]? = some (width w) := by
  intro w
  have h := pair w.val _ _ widths (by simp [size])
  simp only [Array.getElem?_toList] at h
  obtain ⟨a,b,lo,hi,k⟩ := h
  have small : 2 * w.val < limit := by unfold limit; omega
  simp [tables, Nat.mod_eq_of_lt small, Nat.mul_comm w.val 2, lo, hi, width, desc, k]

structure Row where
  pc : Nat
  written : Nat
  status : Nat
  wire : Nat
  heap : Heap
  events : List Event

def Row.count (r : Row) := if r.status = 0 then r.written else 0
def Row.out (r : Row) : Output :=
  ⟨[r.pc,r.count,r.written,r.status,r.wire],r.heap,r.events⟩
def last (d : View) (n : Nat) (h : Heap) :=
  if n = 0 then limit else (h (d.base+(n-1))).toNat
def Row.see (r : Row) (d : View) := last d r.count r.heap
def Row.fused (r : Row) (d : View) : Output := ⟨[r.see d],r.heap,r.events⟩

-- Reference cursor. Use an absolute end test, independent of K's
-- remaining-byte subtraction. The writable capacity is tested last.
def error (stop cap p n k : Nat) :=
  if k = 0 then 2 else if stop < p+k then 3 else if n = cap then 4 else 0

-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
inductive ScanWith (span : Fin 256 → Nat) (b : Bytes) (c d : View) : Nat → Nat → Heap → List Event → Row → Prop
  | done {n h es} : ScanWith span b c d c.len n h es ⟨c.len,n,0,0,h,es⟩
  | failed {p n h es w e} (live : p < c.len) (atPC : b (c.base+p) = w)
      (why : error c.len d.len p n (span w) = e) (bad : e ≠ 0) :
      ScanWith span b c d p n h es ⟨p,n,e,w.val,h,es⟩
  | emit {p n h es w r} (live : p < c.len) (atPC : b (c.base+p) = w)
      (good : error c.len d.len p n (span w) = 0)
      (tail : ScanWith span b c d (p+span w) (n+1) (write h (d.base+n) (word p))
        (.wrote (d.base+n) (word p)::es) r) :
      ScanWith span b c d p n h es r

abbrev Scan := ScanWith width

theorem room {stop cap p n k : Nat} (ok : error stop cap p n k = 0) (size : n ≤ cap) :
    0 < k ∧ p+k ≤ stop ∧ n < cap := by
  unfold error at ok
  repeat' first | omega | split at ok

theorem totalWith (span : Fin 256 → Nat) (b : Bytes) (c d : View) (p n : Nat) (h : Heap) (es : List Event)
    (live : p ≤ c.len) (cap : n ≤ d.len) : ∃ r, ScanWith span b c d p n h es r := by
  by_cases endPC : p = c.len
  · subst p
    exact ⟨_,.done⟩
  let w := b (c.base+p)
  by_cases ok : error c.len d.len p n (span w) = 0
  · obtain ⟨pos,fit,left⟩ := room ok cap
    obtain ⟨r,tail⟩ := totalWith span b c d (p+span w) (n+1) (write h (d.base+n) (word p))
      (.wrote (d.base+n) (word p)::es) fit left
    exact ⟨r,.emit (by omega) rfl ok tail⟩
  · exact ⟨_,.failed (by omega) rfl rfl ok⟩
termination_by c.len-p
decreasing_by
  exact Nat.sub_lt_sub_left (by omega) (Nat.lt_add_of_pos_right (room ok cap).1)

theorem total (b : Bytes) (c d : View) (p n : Nat) (h : Heap) (es : List Event)
    (live : p ≤ c.len) (cap : n ≤ d.len) : ∃ r, Scan b c d p n h es r :=
  totalWith width b c d p n h es live cap

#print axioms lookup
#print axioms total
end PCs
