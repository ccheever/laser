import SClean.Symbolic

/-!
[inferred] Materialize the finite registers and private slots a block can query.
This avoids chains of deferred functional updates during certificate reduction.
-- @ref LLP 0002.003#34-producers — a finite snapshot has the same interpretation at every queried location.
-/
namespace SClean.Tables
open Validator Showcase.FragmentV1 Lower.FragmentV1 Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

abbrev Table := Array (Nat × Term)

structure State where
  source : Table
  target : Table

def get (table : Table) (q : Nat) : Term :=
  ((table.find? (fun pair => pair.1 == q)).map Prod.snd).getD Expressions.zero

def snapshot (keys : List Nat) (values : Nat → Term) : Table :=
  (keys.map (fun q => (q,values q))).toArray

def reify (keys : List Nat) (state : Symbolic.Pair) : State :=
  ⟨snapshot keys state.source,snapshot keys state.target⟩

def interpret (state : State) : Symbolic.Pair := ⟨get state.source,get state.target⟩

def privateNames (instruction : Arm64.Instr) : List Nat :=
  match instruction with
  | .memory _ .x _ 6 (.offset offset) => [100000+offset.toNat]
  | _ => []

def keys (block : BlockData.Block) : List Nat :=
  ((List.range 34) ++ block.live ++ block.out ++ block.afters.toList.flatten ++
    block.source.toList.flatMap privateNames ++
    block.target.toList.flatMap (fun instruction => instruction.toList.flatMap privateNames)).eraseDups

def execute (block : BlockData.Block) : Option State :=
  let selected := keys block
  block.source.zipIdx.foldlM (fun state (instruction,offset) => do
    let next ← Symbolic.step (block.start+offset) (block.afters[offset]?.getD []) instruction
      (block.target[offset]?.getD none) (interpret state)
    return reify selected next) (reify selected (Symbolic.initial block.live))

def check (block : BlockData.Block) : Bool := Symbolic.shape block &&
  match execute block with
  | none => false
  | some state => Symbolic.outputCheck block (interpret state)

/-- Duplicate keys are harmless: every occurrence quotes the same function
value. The theorem does not rely on a producer's uniqueness assertion. -/
theorem get_snapshot (selected : List Nat) (values : Nat → Term) (q : Nat) (member : q ∈ selected) :
    get (snapshot selected values) q = values q := by
  induction selected with
  | nil => contradiction
  | cons head tail ih =>
    by_cases same : head = q
    · subst head
      simp [get,snapshot]
    · have rest : q ∈ tail := (List.mem_cons.mp member).resolve_left (Ne.symm same)
      simpa [get,snapshot,same,Ne.symm same] using ih rest

#print axioms get_snapshot
end SClean.Tables
