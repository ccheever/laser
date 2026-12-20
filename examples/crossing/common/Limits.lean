-- @ref LLP 0049.017.014#chunk-contracts
import Digits

namespace Limits
open Wide Masks Chunks Traverse Digits

def batch (k : Mode) (n : Nat) : Bool := k == Mode.delegate && 80 ≤ n
def cap (k : Mode) (n : Nat) := if batch k n then 16 else n/16*16

def predict (k : Mode) (n pos : Nat) :=
  if pos < cap k n then (hit k,pos/16*16,pos/16*16+16)
  else (if batch k n then 28 else tail k,cap k n,cap k n)

theorem exactly {p k a xs m y pre rest} (h : End p k a xs m y pre rest)
    (view : ByteLeaf.View (ByteView.read m) a xs) :
    let expected := predict k xs.length (xs.findIdx (trigger k))
    y.pc = loc p expected.1 ∧ pre.length = expected.2.1 ∧ y.b.log.length = expected.2.2 := by
  have total := congrArg List.length h.1
  rw [List.length_append] at total
  have extract := index h view
  have good := clean h.2.1.passed
  obtain ⟨eq,_,multiple,why⟩ := h
  dsimp only [predict]
  rcases why with ⟨early,pc,full,_,_,_,_,reads⟩|⟨pos,firstOnly,reads,stop⟩
  · obtain ⟨lt,atHit⟩ := extract pc
    have enough : (xs.findIdx (trigger k)) < cap k xs.length := by
      unfold cap
      split
      · next big =>
        simp [batch] at big
        have := early big.1 big.2
        omega
      · omega
    rw [ite_eq_left enough,reads,Window.price,List.length_append,List.length_take]
    exact ⟨pc,by dsimp;omega,by simp;omega⟩
  · have skipped : pre.length ≤ xs.findIdx (trigger k) := by
      rw [eq,List.findIdx_append,good,ite_eq_right (by omega)];omega
    have endAt : pre.length = cap k xs.length ∧
        y.pc = loc p (if batch k xs.length then 28 else tail k) := by
      rcases stop with ⟨pc,small⟩|⟨mode,pc,large⟩
      · have no : ¬batch k xs.length := by
          intro bad
          simp [batch] at bad
          have := firstOnly bad.1 bad.2
          omega
        rw [cap,ite_eq_right no,ite_eq_right no]
        exact ⟨by omega,pc⟩
      · have big : 80 ≤ xs.length := by omega
        have yes : batch k xs.length := by simp [batch,mode,big]
        rw [cap,ite_eq_left yes,ite_eq_left yes]
        exact ⟨firstOnly mode big,pc⟩
    rw [ite_eq_right (by omega),reads,Window.price]
    exact ⟨endAt.2,endAt.1,endAt.1⟩

-- No cut at zero or at a delimiter in block two on the long path.
example : predict .delegate 79 16 = (74,16,32) := by decide +kernel
example : predict .delegate 80 16 = (28,16,16) := by decide +kernel
example : predict .delegate 80 80 = (28,16,16) := by decide +kernel
example : predict .delegate 81 16 = (28,16,16) := by decide +kernel
example : predict .mixed 80 16 = (42,16,32) := by decide +kernel

-- The older D slots can be touched by pairD or a synthesized
-- immediate to a register at 32 or above. Keep both out of this dialect.
def legacy : Route.Op → Bool
  | .pairD .. => true
  | .imm d _ => 32 ≤ d
  | _ => false

theorem separate {pc w op} (d : Wide.decode pc w = some op) : legacy op = false := by
  unfold Wide.decode at d
  by_cases aligned : pc % 4 == 0
  · simp only [aligned,guard,ite_true,pure,bind,Option.bind] at d
    split at d
    · cases d;rfl
    · cases h : Route.extended pc w with
      | none => simp [h] at d
      | some scalar =>
        rw [h] at d
        cases scalar <;> simp at d <;> try (cases d; rfl)
        all_goals split at d <;> simp_all [failure] <;> subst op <;> simp [legacy] <;> omega
  · simp [aligned,guard,failure,Option.bind] at d

end Limits
