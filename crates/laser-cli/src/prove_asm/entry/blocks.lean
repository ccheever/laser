-- @ref LLP 0049.017.012.000#independently-checked-labels
namespace Blocks
open Group

structure Node where
  pc : Nat
  lo : Nat
  hi : Nat
  phase : Nat
  facts : Facts
  projection : MapWords
  body : Trip

structure Network where
  enter : Trip
  nodes : List Node

def assemble (values : Bool) (ps : List Param) (root : Nat) (primary : Cut)
    (points : List (Cut × Nat × Nat)) (writes : List Nat) (code : List Code) : Option Network := do
  let v ← viewFor ps root
  let cuts := points.map Prod.fst
  guard (cuts.map Cut.pc).Nodup
  let target := fun pc => (cuts.find? (fun c => c.pc == pc)).map (fun c => (pc,c))
  let get := CodeIndex.read code
  let walk := fun pc regs =>
    explore values true false 1 get writes v target (min code.length 256) pc true regs 0 [] .unset
  let enter ← walk 0 (start false 0 ps)
  let nodes ← points.zipIdx.mapM fun ((c,lo,hi),j) => do
    guard (c.carried.map Prod.fst == primary.carried.map Prod.fst)
    let body ← walk c.pc (← headerEnv v c)
    return Node.mk c.pc lo hi (points.length-(j+1)) c.facts (sums 2 c.carried) body
  return ⟨enter,nodes⟩

namespace Network

def period (g : Network) := g.nodes.length + 1
def lookup (g : Network) (dst : Nat) := g.nodes.find? fun node => node.pc == dst

def walk (g : Network) (len : Nat) (high : Nat → Inputs) : Nat → Next
  | 0 => fun _ _ _ _ _ => none
  | fuel+1 => fun dst i left xs m => do
    let node ← g.lookup dst
    let r := widen (slots i left xs) (high fuel)
    node.body.run (machineAt r) len (g.walk len high fuel) m emptyInputs 0

def run (g : Network) (l : Nat) (r : Wide) (high : Nat → Inputs) (m : Cells) :=
  let len := (low r l).toNat
  g.enter.run (machineAt r) len (g.walk len high (len*g.period + g.period)) m emptyInputs 0

def accept (g : Network) (phase : Nat) : Edge := fun used lo hi f t =>
  match t with
  | .again i l vs dst =>
    match g.lookup dst with
    | none => false
    | some node =>
      decide (node.phase < g.period ∧ (used = true ∨ node.phase < phase) ∧
        node.lo ≤ lo ∧ hi ≤ node.hi) && fits node.facts node.projection f (.again i l vs)
  | _ => false

def verifies (g : Network) (p : Counted) (node : Node) :=
  node.body.zeros && node.projection.all (earlier 0) &&
    check (g.accept node.phase) p 256 false node.lo node.hi (header node.projection) 0
      (specialize node.facts node.body)

def validates (g : Network) (p : Counted) (l : Nat) :=
  g.enter.zeros && g.nodes.all (g.verifies p) &&
    check (g.accept g.period) p 256 false 0 (2^32-1) ⟨.lit 0,.arg l,p.initial⟩ 0 g.enter

-- Consume a source iteration or descend in the declared order. Even at
-- zero length there is room for every remaining forward transfer.
theorem edges (g : Network) (p : Counted) (len : Nat) (small : len < 2^32)
    (valid : g.nodes.all (g.verifies p)) (high : Nat → Inputs) (fuel : Nat)
    (total phase : Nat) (a : Inputs) (bound : total*g.period+phase ≤ fuel) :
    EdgeOK (g.accept phase) p len total a (g.walk len high fuel) := by
  induction fuel using Nat.strongRecOn generalizing total phase a with
  | ind fuel ih =>
    intro used lo hi f b t edge i n eq mi ma rank spent s mem ix rem
    cases t <;> simp only [accept, Bool.false_eq_true] at edge
    rename_i x y vs dst
    cases found : g.lookup dst with
    | none => simp [found] at edge
    | some node =>
      simp only [found, Bool.and_eq_true, decide_eq_true_eq] at edge
      obtain ⟨⟨limit, forward, lower, upper⟩, fit⟩ := edge
      have decrease : n*g.period + node.phase < total*g.period + phase := by
        by_cases consumed : n < total
        · have lt := Nat.mul_le_mul_right g.period (show n+1 ≤ total by omega)
          rw [Nat.succ_mul] at lt
          omega
        have same : n = total := by omega
        rcases forward with took | later
        · exact False.elim (consumed (spent took))
        rw [same]
        omega
      have ok := List.all_eq_true.mp valid node (List.mem_of_find?_eq_some found)
      simp only [verifies, Bool.and_eq_true] at ok
      obtain ⟨holds,ex,el,es⟩ := fits_ok ok.1.2 fit a s
      rw [← ex, ← el, ix, rem] at es holds
      rw [Trip.run,es]
      unfold wordsAt
      rw [← ex, ← el, ix, rem]
      cases fuel with
      | zero => omega
      | succ k =>
        rw [walk]
        simp only [found, Option.bind_eq_bind, Option.bind_some]
        rw [Trip.transport _ _ _ (machineValue _), low_widen,
          ← Trip.transport _ _ _ (wordValue _), ← specialize_run holds]
        exact checked_run _ p len n _ _ small (ih k (by omega) n node.phase _ (by omega))
          _ _ _ _ _ _ _ ok.2 i n eq (by omega) (by omega) (Nat.le_refl _) (by simp)
          emptyInputs (fun _ _ => rfl) mem rfl rfl

theorem allLengths (g : Network) (p : Counted) (l : Nat) (ok : g.validates p l)
    (r : Wide) (high : Nat → Inputs) (m : Cells) :
    g.enter.fullStatus ∧ (∀ node ∈ g.nodes, node.body.fullStatus) ∧
      Together (low r l).toNat (p.run l (low r) m) (g.run l r high m) := by
  simp only [validates, Bool.and_eq_true] at ok
  refine ⟨g.enter.status ok.1.1, ?_, ?_⟩
  · intro node h
    have v := List.all_eq_true.mp ok.1.2 node h
    simp only [verifies, Bool.and_eq_true] at v
    exact node.body.status v.1.1
  rw [run, Trip.transport _ _ _ (machineValue _),
    ← Trip.transport _ _ _ (wordValue _), Counted.run]
  let n := (low r l).toNat
  have small : n < 2^32 := (low r l).isLt
  exact checked_run _ p n n (low r) _ small (g.edges p n small ok.1.2 high _ n g.period _ (Nat.le_refl _))
    _ _ _ _ _ _ _ ok.2 0 n (Nat.zero_add _) (Nat.zero_le _) (by omega) (Nat.le_refl _)
    (by simp) emptyInputs (fun _ _ => rfl) m rfl (by simp [E.eval, n])

end Network
end Blocks
