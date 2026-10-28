import SPromote.Placement

/-!
[inferred] The certificate exposes a proposed fixed point and coloring, rather
than trusting the allocator's graph construction or iteration order.
-- @ref LLP 0002.003#118-s4-the-route — certify live placement at every CFG edge and write.
-/
namespace SPromote.Liveness
open Placement

structure Node where
  live : List Nat
  uses : List Nat
  definitions : List Nat
  successors : List Nat
  deriving Repr, DecidableEq

def carried (node : Node) (out : List Nat) : Bool :=
  out.all (fun q => node.definitions.contains q || node.live.contains q)

def inputs (node : Node) : Bool := node.uses.all (fun q => node.live.contains q)

def interference (plan : Nat → Nat) (node : Node) (out : List Nat) : Bool :=
  node.definitions.all fun destination =>
    out.all fun q => decide (q = destination) || decide (plan q ≠ plan destination)

def check (plan : Nat → Nat) (node : Node) (out : List Nat) : Bool :=
  inputs node && carried node out && interference plan node out

structure Valid (plan : Nat → Nat) (node : Node) (out : List Nat) : Prop where
  inputsLive : ∀ q ∈ node.uses, q ∈ node.live
  carriedLive : ∀ q ∈ out, q ∉ node.definitions → q ∈ node.live
  writesSafe : ∀ destination ∈ node.definitions, WriteSafe plan destination out

theorem check_sound (plan : Nat → Nat) (node : Node) (out : List Nat)
    (checked : check plan node out = true) : Valid plan node out := by
  simp only [check, inputs, carried, interference, Bool.and_eq_true, List.all_eq_true] at checked
  refine ⟨?_, ?_, ?_⟩
  · intro q member
    exact List.contains_iff_mem.mp (checked.1.1 q member)
  · intro q member undefined
    have h := checked.1.2 q member
    simp only [Bool.or_eq_true, List.contains_iff_mem] at h
    exact h.resolve_left undefined
  · intro destination defined q member different
    have h := checked.2 destination defined q member
    simpa only [different, decide_false, Bool.false_or, decide_eq_true_eq] using h

theorem assignment_valid (plan : Nat → Nat) (node : Node) (out : List Nat)
    (assignment : Assignment Nat Value)
    (checked : check plan node out = true)
    (readShape : assignment.inputs = node.uses)
    (writeShape : node.definitions = [assignment.destination]) :
    AssignmentValid plan node.live out assignment := by
  have valid := check_sound plan node out checked
  refine ⟨?_, ?_, ?_⟩
  · simpa only [readShape] using valid.inputsLive
  · intro q member different
    exact valid.carriedLive q member (by simpa only [writeShape, List.mem_singleton] using different)
  · exact valid.writesSafe assignment.destination (by simp [writeShape])

theorem assignment_at_node (plan : Nat → Nat) (node : Node) (out : List Nat)
    (assignment : Assignment Nat Value)
    (source target : Store Nat Value)
    (checked : check plan node out = true)
    (readShape : assignment.inputs = node.uses)
    (writeShape : node.definitions = [assignment.destination])
    (related : Related plan node.live source target) :
    Related plan out (assignment.run source) ((assignment.rename plan).run target) :=
  assignment_sound plan node.live out assignment source target
    (assignment_valid plan node out assignment checked readShape writeShape) related

def edgeCheck (node next : Node) : Bool := next.live.all (fun q => node.live.contains q)

theorem edgeCheck_sound (plan : Nat → Nat) (node next : Node)
    (source target : Store Nat Value) (checked : edgeCheck node next = true)
    (related : Related plan node.live source target) :
    Related plan next.live source target := by
  apply related_mono plan next.live node.live source target _ related
  intro q member
  exact List.contains_iff_mem.mp (List.all_eq_true.mp checked q member)

theorem overlapping_live_equal (plan : Nat → Nat) (live : List Nat)
    (source target : Store Nat Value) (related : Related plan live source target)
    (a b : Nat) (ha : a ∈ live) (hb : b ∈ live) (same : plan a = plan b) :
    source a = source b := by
  rw [related a ha, related b hb, same]

def injectiveCheck (plan : Nat → Nat) (live : List Nat) : Bool :=
  live.all fun a => live.all fun b => decide (plan a ≠ plan b) || decide (a = b)

theorem injectiveCheck_sound (plan : Nat → Nat) (live : List Nat)
    (checked : injectiveCheck plan live = true) :
    ∀ a ∈ live, ∀ b ∈ live, plan a = plan b → a = b := by
  intro a ha b hb same
  have h := List.all_eq_true.mp (List.all_eq_true.mp checked a ha) b hb
  simpa only [same, ne_eq, not_true_eq_false, decide_false, Bool.false_or,
    decide_eq_true_eq] using h

#print axioms assignment_at_node
#print axioms injectiveCheck_sound
end SPromote.Liveness
