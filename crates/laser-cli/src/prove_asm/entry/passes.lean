-- @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
namespace Ranges
open Group Blocks

structure Range where
  setup : List Stmt
  iv : Nat
  body : List Stmt
  points : List (Cut × Nat × Nat)

def Range.ids (r : Range) : List Nat :=
  (r.points.head?.map (fun x => x.1.carried.map Prod.fst)).getD []

def Range.stage (r : Range) (root : Nat) (edit : Bool) (env : Env) : Option Stage := do
  let ids := r.ids
  guard (!r.points.isEmpty && r.points.all fun (c,_,_) => c.carried.map Prod.fst == ids)
  guard (List.Nodup (r.iv :: root :: ids))
  let setup ← setupLocals env r.setup
  let body ← sourceTrip ⟨[],r.iv,root,r.body,.lit 0⟩ edit ids 257
    ((r.iv, .data (.arg 0)) :: arguments ids) 0 r.body
  return ⟨⟨← ids.mapM (datum setup),body,.lit 0⟩,r.points.map (fun p => p.1.pc)⟩

def following (root : Nat) (edit : Bool) (post : List Stmt) (results : List Term) :
    List Range → Env → Option Rest
  | [], env => do
    let finalEnv ← setupLocals env post
    let x :: xs ← results.mapM (Term.resolve finalEnv) | none
    return .result x xs
  | r :: rs, env => do
    let st ← r.stage root edit env
    return .pass st (← following root edit post results rs (arguments r.ids))

structure Program where
  first : Stage
  tail : Rest

def sourceFor (ps : List Param) (root : Nat) (rs : List Range) (post : List Stmt) (results : List Term) :
    Option Program := do
  let v ← viewFor ps root
  let r :: rest := rs | none
  return ⟨← r.stage root v.edit (start true 0 ps),
    ← following root v.edit post results rest (arguments r.ids)⟩

-- A read-only range cannot use its owner's write permission, even if
-- another range in the same entry modifies the view.
def writesView : Nat → List Stmt → Bool
  | 0, _ | _, [] => false
  | _+1, .store .. :: _ => true
  | d+1, .branch _ y n :: rest => writesView d y || writesView d n || writesView d rest
  | d+1, _ :: rest => writesView d rest

def assemble (mode markJumps : Bool) (ps : List Param) (root : Nat) (rs : List Range)
    (fields : Nat) (writes : List Nat) (code : List Code) : Option Network := do
  let v ← viewFor ps root
  let first :: _ := rs | none
  let points := rs.flatMap fun r => r.points.map fun p => (p,writesView 257 r.body)
  let cuts := points.map fun p => p.1.1
  guard (cuts.map Cut.pc).Nodup
  let target := fun pc => (cuts.find? (fun c => c.pc == pc)).map (fun c => (pc,c))
  let get := CodeIndex.read code
  let walk := fun permit pc regs =>
    explore mode permit markJumps fields get writes v target (min code.length 256) pc true regs 0 [] .unset
  let enter ← walk (writesView 257 first.body) 0 (start false 0 ps)
  let nodes ← points.zipIdx.mapM fun (((c,lo,hi),permit),j) => do
    let body ← walk permit c.pc (← headerEnv v c)
    return Node.mk c.pc lo hi (points.length-(j+1)) c.facts (sums 2 c.carried) body
  return ⟨enter,nodes⟩

def Program.sourceRun (p : Program) (l : Nat) (a : Inputs) (m : Cells) :=
  let len := (a l).toNat
  p.first.code.foldWith (p.tail.run len) len len 0 (evaluate p.first.code.initial a) m

def Program.machineRun (p : Program) (g : Network) (l : Nat) (r : Wide)
    (high : Nat → Inputs) (m : Cells) :=
  let len := (low r l).toNat
  g.enter.run (machineAt r) len
    (g.walk len high (p.tail.budget g len + len*g.period + g.period)) m emptyInputs 0

def Stage.small (st : Stage) := st.code.initial.all Group.small && bounded st.code.body

def Rest.small : Rest → Bool
  | .result x more => (x :: more).all Group.small
  | .pass st tail => st.small && tail.small

def preflight (p : Program) (g : Network) :=
  p.first.small && p.tail.small && bounded g.enter &&
    g.nodes.all fun node => bounded node.body &&
      [false,true].all fun initial =>
        bounded (specialize (withIndex initial node.facts) node.body)

def Program.entryCheck (p : Program) (g : Network) (mode : Bool) (l : Nat) :=
  visits (accept g p.first p.tail g.period) (p.first.selected mode) 256 false 0 (2^32-1)
    ⟨.lit 0,.arg l,p.first.code.initial⟩ 0 g.enter

def validates (p : Program) (g : Network) (mode : Bool) (l : Nat) :=
  g.enter.zeros && g.nodes.all (fun n => n.body.zeros) &&
    (Rest.pass p.first p.tail).valid g mode && p.entryCheck g mode l

theorem allLengths (p : Program) (g : Network) (mode : Bool) (l : Nat)
    (ok : validates p g mode l) (r : Wide) (high : Nat → Inputs) (m : Cells) :
    g.enter.fullStatus ∧ (∀ node ∈ g.nodes, node.body.fullStatus) ∧
      Together (low r l).toNat (p.sourceRun l (low r) m) (p.machineRun g l r high m) := by
  simp only [validates, Rest.valid, Bool.and_eq_true] at ok
  obtain ⟨⟨⟨entry, nodes⟩, first, tail⟩, walk⟩ := ok
  refine ⟨g.enter.status entry, fun node h => node.body.status (List.all_eq_true.mp nodes node h), ?_⟩
  rw [Program.machineRun, Trip.transport _ _ _ (machineValue _),
    ← Trip.transport _ _ _ (wordValue _), Program.sourceRun]
  let n := (low r l).toNat
  have small : n < 2^32 := (low r l).isLt
  have edge := stageRun g p.first p.tail mode n high small first
    (restored g mode n high small p.tail tail) _ n g.period (low r) (Nat.le_refl _) (by simp)
  have proof := verified _ _ _ n n _ _ small edge _ _ _ _ _ _ _ walk 0 n (Nat.zero_add _)
    (Nat.zero_le _) (by omega) (Nat.le_refl _) (by simp) emptyInputs
    (fun _ _ => rfl) m rfl (by simp [E.eval, n])
  unfold Stage.selected at proof
  split at proof
  · rw [compact_foldWith] at proof
    exact proof
  exact proof

end Ranges
