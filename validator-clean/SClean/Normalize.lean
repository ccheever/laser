import SClean.Expressions
import Validator.Lower.ScalarBridge

/-!
[inferred] Normalize only proved scalar identities used by the existing
forwarding pass. Arithmetic constants remain kernel computations.
-- @ref LLP 0002.003#34-producers — equal value numbers must denote equal ISA values.
-/
namespace SClean.Expressions
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem field_lsl (value : Addr) (amount : Fin 64) :
    Operation.eval (.field .x64 false ((64-amount.val)%64) (63-amount.val)) value 0 0 0 = value <<< amount.val := by
  have actual := congrArg (fun s : Arm64.State => s.x 0)
    (Lower.lsl_value ({x := fun _ => value} : Arm64.State) 0 0 amount)
  simpa only [Arm64.execBitfield,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq,show (0 : Arm64.Reg).toNat < 31 from by decide,
    ↓reduceDIte,show (0 : Fin 31).val = (0 : Arm64.Reg).toNat from rfl,↓reduceIte] using actual

theorem multiply_shift (value : Addr) (amount : Nat) :
    Operation.eval (.multiply .x64 false) value (BitVec.twoPow 64 amount) 0 0 = value <<< amount := by
  simpa [Operation.eval,Arm64.Width.bits] using BitVec.mul_twoPow_eq_shiftLeft value amount

def basic (operation : Operation) (a b c d : Term) : Term :=
  match operation with
  | .narrow .x64 => a
  | .shift .x64 .lsl 0 => a
  | .wide width .movz immediate amount => apply (.wide width .movz immediate amount) zero
  | .wide width .movn immediate amount => apply (.wide width .movn immediate amount) zero
  | .logic .x64 .orr false false => if a = zero then b else apply operation a b c d
  | _ => apply operation a b c d

theorem basic_eval (operation : Operation) (a b c d : Term) (environment : Variable → Addr) :
    (basic operation a b c d).eval environment = operation.eval (a.eval environment) (b.eval environment) (c.eval environment) (d.eval environment) := by
  cases operation with
  | narrow width => cases width <;> simp [basic,Operation.eval,Arm64.Width.bits]
  | shift width kind amount =>
    cases width <;> cases kind <;> cases amount <;> simp [basic,Operation.eval,Arm64.shift,Arm64.Width.bits]
  | wide width kind immediate amount =>
    cases kind <;> simp [basic,Operation.eval,zero,Term.eval]
  | logic width kind invert flags =>
    cases width <;> cases kind <;> cases invert <;> cases flags <;>
      simp only [basic,apply_eval]
    split
    · rename_i equal
      rw [equal]
      simp [zero,Term.eval,Operation.eval,Arm64.Width.bits]
    · exact apply_eval _ _ _ _ _ _
  | _ => simp only [basic,apply_eval]

def smart (operation : Operation) (a b c d : Term) : Term :=
  match operation with
  | .multiply .x64 false =>
    match b with
    | .literal value =>
      let amount := value.toNat.log2
      if value = BitVec.twoPow 64 amount ∧ c = zero then basic (.shift .x64 .lsl amount) a zero zero zero
      else basic operation a b c d
    | _ => basic operation a b c d
  | .field .x64 false rotate top =>
    let amount := 63-top
    if top < 64 ∧ rotate = (64-amount)%64 then basic (.shift .x64 .lsl amount) a zero zero zero
    else basic operation a b c d
  | _ => basic operation a b c d

theorem smart_eval (operation : Operation) (a b c d : Term) (environment : Variable → Addr) :
    (smart operation a b c d).eval environment = operation.eval (a.eval environment) (b.eval environment) (c.eval environment) (d.eval environment) := by
  cases operation with
  | multiply width subtract =>
    cases width <;> cases subtract <;> simp only [smart]
    · exact basic_eval _ _ _ _ _ _
    · exact basic_eval _ _ _ _ _ _
    · cases b with
      | input q => exact basic_eval _ _ _ _ _ _
      | apply op x y z w => exact basic_eval _ _ _ _ _ _
      | literal value =>
        change (if value = BitVec.twoPow 64 value.toNat.log2 ∧ c = zero then
          basic (.shift .x64 .lsl value.toNat.log2) a zero zero zero
          else basic (.multiply .x64 false) a (.literal value) c d).eval environment = _
        by_cases equal : value = BitVec.twoPow 64 value.toNat.log2 ∧ c = zero
        · rw [if_pos equal,basic_eval,equal.2]
          have shifted := BitVec.mul_twoPow_eq_shiftLeft (a.eval environment) value.toNat.log2
          rw [←equal.1] at shifted
          simpa [Operation.eval,Arm64.Width.bits,Arm64.shift,Term.eval,zero] using shifted.symm
        · rw [if_neg equal]
          exact basic_eval _ _ _ _ _ _
    · exact basic_eval _ _ _ _ _ _
  | field width signed rotate top =>
    cases width <;> cases signed <;> simp only [smart]
    · exact basic_eval _ _ _ _ _ _
    · exact basic_eval _ _ _ _ _ _
    · split
      · rename_i shape
        rw [basic_eval]
        have amount : 63-top < 64 := by omega
        have upper : 63-(63-top) = top := by omega
        have field := field_lsl (a.eval environment) ⟨63-top,amount⟩
        simp only [show (⟨63-top,amount⟩ : Fin 64).val = 63-top from rfl,upper] at field
        rw [shape.2]
        simpa [Operation.eval,Arm64.Width.bits,Arm64.shift] using field.symm
      · exact basic_eval _ _ _ _ _ _
    · exact basic_eval _ _ _ _ _ _
  | _ => simp only [smart]; exact basic_eval _ _ _ _ _ _

def Term.normalize : Term → Term
  | .input q => .input q
  | .literal value => .literal value
  | .apply operation a b c d => smart operation a.normalize b.normalize c.normalize d.normalize

theorem Term.normalize_eval (term : Term) (environment : Variable → Addr) :
    term.normalize.eval environment = term.eval environment := by
  induction term with
  | input q => rfl
  | literal value => rfl
  | apply operation a b c d ia ib ic id =>
    simp only [Term.normalize,smart_eval,ia,ib,ic,id,Term.eval]

#print axioms field_lsl
#print axioms multiply_shift
#print axioms Term.normalize_eval
end SClean.Expressions
