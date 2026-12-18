-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import ArmBlock
namespace ArmBlock.Values
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- A pure action may change the machine state but must be independent
-- of the environment. All memory effects need separate evidence.
def independent : Action → Bool
  | .loadPost .. | .loadWW .. | .load .. | .store .. |
    .loadQ .. | .loadQQ .. | .adr .. => false
  | .nop | .copyWide .. | .longPairs .. | .addDouble .. | .sumDouble .. |
    .lowDouble .. | .dupLast .. | .mov .. | .keepWord .. | .insertDouble .. |
    .copy .. | .clz .. | .shr .. | .add .. | .sub .. | .and32 .. | .adds32 .. |
    .orShift .. | .subs32 .. | .cmpExtended .. | .cmp .. | .ccmp .. | .select .. |
    .csneg .. | .csinc .. | .dup .. | .vectorCmp .. | .transposeEven .. |
    .table .. | .vectorAdd .. | .sum .. | .lowLane .. => true

def empty : Env := ⟨0,fun _ => none,0⟩

inductive Head where
  | pure (pc : Nat) (state : State)
  | fork (test : Bool) (yes no : Nat)
  | read (d a b : Nat)
  | write (d a : Nat) (off : Addr)
  | pair (d b a : Nat) (off : Addr)
  | output (wide : Bool) (d a : Nat) (off : Addr)
  | ret
  | stop

def ordinary (pc : Nat) (s : State) (a : Action) : Head :=
  if independent a then
    match exec empty pc s a with
    | some t => .pure (pc+1) t
    | none => .stop
  else .stop

def observe (pc : Nat) (s : State) : Option Op → Head
  | some (.act (.store d a off)) => .output false d a off
  | some (.act a) => ordinary pc s a
  | some (.jump k) => .pure k s
  | some (.zero a k) => .fork (s.low a == 0) k (pc+1)
  | some (.nonzero a k) => .fork (s.low a == 0) (pc+1) k
  | some (.branch c k) => .fork (s.f.test c) k (pc+1)
  | some (.loadByte d a b) => .read d a b
  | some (.storePost d a off) => .write d a off
  | some (.pairStore d b a off) => .pair d b a off
  | some (.output64 d a off) => .output true d a off
  | some .ret => .ret
  | _ => .stop

variable {pc : Nat} {s : State} {code : Option Op}

def Performs (code : Option Op) (pc : Nat) (s : State) (k : Nat) (t : State) :=
  ∃ op, code = some op ∧ ∀ e, next e pc s op = some (k,t)

theorem pureStep {k t} (h : observe pc s code = .pure k t) :
    Performs code pc s k t := by
  cases code with
  | none => contradiction
  | some op =>
    cases op <;> try contradiction
    case jump => cases h; exact ⟨_,rfl,fun _ => rfl⟩
    case act a =>
      have same (e : Env) (ok : independent a = true) :
          exec e pc s a = exec empty pc s a := by
        cases a <;> first | rfl | contradiction
      have step : ordinary pc s a = .pure k t := by
        cases a <;> first | exact h | contradiction
      unfold ordinary at step
      split at step
      · rename_i ok
        split at step
        · rename_i u act
          cases step
          exact ⟨_,rfl,fun e => by rw [next,same e ok,act]; rfl⟩
        contradiction
      contradiction

theorem forkStep {b y n} (h : observe pc s code = .fork b y n) :
    Performs code pc s (if b then y else n) s := by
  cases code with
  | none => contradiction
  | some op =>
    cases op <;> try contradiction
    case act a =>
      cases a <;> simp [observe,ordinary,independent,exec] at h
    case branch | zero => cases h; exact ⟨_,rfl,fun _ => rfl⟩
    case nonzero =>
      cases h
      exact ⟨_,rfl,fun _ => by simp [next]⟩

def Head.instruction : Head → Option Op
  | .read d a b => some (.loadByte d a b)
  | .write d a off => some (.storePost d a off)
  | .pair d b a off => some (.pairStore d b a off)
  | .output false d a off => some (.act (.store d a off))
  | .output true d a off => some (.output64 d a off)
  | .ret => some .ret
  | _ => none

theorem exactOp {op} (h : (observe pc s code).instruction = some op) : code = some op := by
  cases code with
  | none => contradiction
  | some a =>
    cases a <;> try contradiction
    case act ins =>
      cases ins <;> try contradiction
      exact h
    all_goals exact h

end ArmBlock.Values
