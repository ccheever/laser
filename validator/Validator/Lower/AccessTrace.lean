import Validator.Lower.Fetch

/-!
[inferred] Data accesses only: instruction fetches are already covered by
Placed/Fetches. The traced interpreter fetches and decodes exactly as step does.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — observable data addresses.
-/
namespace Validator.Lower

structure Access where
  load : Bool
  addr : Addr
  bytes : Nat

def accesses (i : Arm64.Instr) (s : Arm64.State) : List Access :=
  match i with
  | .memory load size _ r mode => [⟨load,(Arm64.address s r mode).1,size.bytes⟩]
  | .literal vec _ off => [⟨true,s.pc+off,if vec then 16 else 8⟩]
  | .pair load w _ _ r mode =>
    let a := (Arm64.address s r mode).1
    [⟨load,a,w.bits/8⟩,⟨load,a+BitVec.ofNat 64 (w.bits/8),w.bits/8⟩]
  | _ => []

def stepTrace (s : Arm64.State) : Option (Arm64.State × List Access) := do
  let i ← Arm64.decode (s.mem.readLE s.pc 4)
  return (Arm64.exec i s,accesses i s)

def runTrace : Nat → Arm64.State → Option (Arm64.State × List Access)
  | 0,s => some (s,[])
  | n+1,s => do
    let (t,a) ← stepTrace s
    let (u,b) ← runTrace n t
    return (u,a++b)

theorem stepTrace_agrees (s : Arm64.State) : (stepTrace s).map Prod.fst = Arm64.step s := by
  cases hd : Arm64.decode (s.mem.readLE s.pc 4) <;> simp [stepTrace,Arm64.step,hd]

theorem runTrace_agrees (n : Nat) (s : Arm64.State) :
    (runTrace n s).map Prod.fst = Arm64.run n s := by
  induction n generalizing s with
  | zero => rfl
  | succ n ih =>
    cases hd : Arm64.decode (s.mem.readLE s.pc 4) with
    | none => simp [runTrace,stepTrace,Arm64.run,Arm64.step,hd]
    | some i =>
      simp only [runTrace,stepTrace,hd,Option.bind_some,Arm64.run,Arm64.step]
      cases hr : runTrace n (Arm64.exec i s) with
      | none => simpa [hr] using ih (Arm64.exec i s)
      | some p => simpa [hr] using ih (Arm64.exec i s)

def Allowed (a : Showcase.Spec.Args) (e : Access) : Prop :=
  ∀ k, k < e.bytes → (if e.load then sourceRegion a else outputRegion a).Contains (e.addr+BitVec.ofNat 64 k)

def SafePath (a : Showcase.Spec.Args) : List Arm64.Instr → Arm64.State → Prop
  | [],_ => True
  | i::is,s => (∀ e ∈ accesses i s, Allowed a e) ∧ SafePath a is (Arm64.exec i s)

#print axioms stepTrace_agrees
#print axioms runTrace_agrees
end Validator.Lower
