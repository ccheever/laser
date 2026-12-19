-- @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
namespace Ranges
open Group Blocks

structure Stage where
  code : Counted
  labels : List Nat

inductive Rest where
  | result (first : E) (more : List E)
  | pass (stage : Stage) (tail : Rest)

def evaluate (xs : List E) (a : Inputs) := xs.map fun x => x.eval a emptyInputs

-- Source execution is independent of machine labels, budgets and replay mode.
def Rest.run (len : Nat) : Rest → Finish
  | .result x more => fun i vs m =>
    let a := slots (.ofNat 32 i) 0 vs
    some ⟨0, x.eval a emptyInputs, m, [], evaluate more a⟩
  | .pass st tail => fun i vs m =>
    st.code.foldWith (tail.run len) len len 0
      (evaluate st.code.initial (slots (.ofNat 32 i) 0 vs)) m

def Rest.budget (g : Network) (len : Nat) : Rest → Nat
  | .result .. => 0
  | .pass _ tail => tail.budget g len + len*g.period + g.period

-- A label reached exclusively on range entry can reuse index = 0.
-- The graph scan is only a hint. Even an incorrect hint would have
-- to pass the positive arrival check on *every* transfer below.
def targets (dst : Nat) : Trip → Bool
  | .again _ _ _ pc => pc == dst
  | .test _ a b | .less _ _ a b => targets dst a || targets dst b
  | .read _ t | .write _ _ t | .span _ _ t => targets dst t
  | .done .. => false

def Stage.initial (st : Stage) (g : Network) (dst : Nat) :=
  !g.nodes.any fun n => st.labels.contains n.pc && targets dst n.body

def Stage.localEdge (st : Stage) (g : Network) (phase : Nat) : Edge := fun used lo hi f t =>
  match t with
  | .again _ _ _ dst => st.labels.contains dst &&
    (!st.initial g dst || (phase == g.period && !used)) && g.accept phase used lo hi f t
  | _ => false

-- The outgoing index is the original length. The exhausted count can
-- itself become the new index without a move. A fresh zero works too.
def restart (f : Frame) (setup : List E) (t : Trip) : Frame :=
  let i := match t with
    | .again i .. => if same (.lit 0) i then E.lit 0 else f.left
    | _ => f.left
  ⟨i,f.index,setup.map (plug f 0)⟩

def Rest.transition (g : Network) (f : Frame) (t : Trip) : Rest → Bool
  | .result x more =>
    match t with
    | .done status y ys =>
      same (.lit 0) status && (x :: more).all (earlier 0) &&
      sameList ((x :: more).map (plug f 0)) (y :: ys)
    | _ => false
  | .pass st _ =>
    st.code.initial.all (earlier 0) &&
      st.localEdge g g.period false 0 (2^32-1) (restart f st.code.initial t) t

def accept (g : Network) (st : Stage) (tail : Rest) (phase : Nat) : Edge :=
  fun used lo hi f t => st.localEdge g phase used lo hi f t ||
    (hi == 0 && tail.transition g f t)

def Stage.selected (st : Stage) (values : Bool) := if values then compact st.code else st.code

def atHeader (initial : Bool) (q : MapWords) : Frame :=
  ⟨if initial then .lit 0 else .arg 0, .arg 1, q⟩

def withIndex (initial : Bool) (fs : Facts) :=
  if initial then (Fact.mk 0 false 0) :: fs else fs

def validNode (g : Network) (mode : Bool) (st : Stage) (tail : Rest) (node : Node) :=
  node.projection.all (earlier 0) &&
    visits (accept g st tail node.phase) (st.selected mode) 256 false node.lo node.hi
      (atHeader (st.initial g node.pc) node.projection) 0
      (specialize (withIndex (st.initial g node.pc) node.facts) node.body)

def validStage (g : Network) (mode : Bool) (st : Stage) (tail : Rest) :=
  g.nodes.all fun node => !st.labels.contains node.pc || validNode g mode st tail node

def Rest.valid (g : Network) (mode : Bool) : Rest → Bool
  | .result .. => true
  | .pass st tail => validStage g mode st tail && tail.valid g mode

theorem pluggedList {xs : List E} (early : xs.all (earlier 0)) (f : Frame) (a s : Inputs) :
    ((xs.map (plug f 0)).map fun e => e.eval a s) = evaluate xs (f.args a s) := by
  simp only [List.map_map, Function.comp_def, plugged, evaluate]
  exact List.map_congr_left fun x h => no_samples x (List.all_eq_true.mp early x h) _ _

def EndOK (g : Network) (len : Nat) (high : Nat → Inputs) (tail : Rest) :=
  ∀ fuel, tail.budget g len ≤ fuel → ∀ f t, tail.transition g f t → ∀ a s m b,
    f.index.eval a s = BitVec.ofNat 32 len → f.left.eval a s = 0 →
    Together len (tail.run len len (values f a s) m)
      (t.run (wordsAt a) len (g.walk len high fuel) m s b)

theorem observed (g : Network) (len : Nat) (high : Nat → Inputs) (x : E) (more : List E) :
    EndOK g len high (.result x more) := by
  intro fuel _ f t ok a s m b ix rem
  cases t <;> simp only [Rest.transition, Bool.and_eq_true, Bool.false_eq_true] at ok
  have matchAll := sameList_eval ok.2 a s
  rw [pluggedList ok.1.2] at matchAll
  have args : f.args a s = slots (.ofNat 32 len) 0 (values f a s) := by
    unfold Frame.args values
    rw [ix, rem]
  simp only [args, evaluate, List.map_cons, List.cons.injEq] at matchAll
  simp only [Rest.run, Trip.run, wordsAt, ← same_eval ok.1.1 a s, matchAll.1, matchAll.2, evaluate]
  exact ⟨_,rfl,rfl,rfl,by simp⟩

theorem stageRun (g : Network) (st : Stage) (tail : Rest) (mode : Bool)
    (len : Nat) (high : Nat → Inputs) (small : len < 2^32)
    (valid : validStage g mode st tail) (finish : EndOK g len high tail)
    (fuel total phase : Nat) (a : Inputs) (bound : tail.budget g len + total*g.period + phase ≤ fuel)
    (start : phase = g.period → total = len) :
    EdgeWith (tail.run len) (accept g st tail phase) (st.selected mode) len total a
      (g.walk len high fuel) := by
  induction fuel using Nat.strongRecOn generalizing total phase a with
  | ind fuel ih =>
    intro used lo hi f b t edge i n eq mi ma rank spent s mem ix rem
    simp only [accept, Bool.or_eq_true, Bool.and_eq_true, beq_iff_eq] at edge
    rcases edge with localStep | ⟨zero, jump⟩
    case inr =>
      have z : n = 0 := by omega
      subst n
      simp only [Nat.add_zero] at eq
      subst i
      rw [Counted.foldWith]
      exact finish fuel (by omega) f t jump a s mem b ix rem
    cases t <;> simp only [Stage.localEdge, Network.accept, Bool.and_eq_true, Bool.false_eq_true] at localStep
    rename_i x y vs dst
    cases found : g.lookup dst with
    | none => simp [found] at localStep
    | some node =>
      simp only [found, Bool.and_eq_true, decide_eq_true_eq] at localStep
      obtain ⟨⟨label, arrival⟩, ⟨limit, forward, lower, upper⟩, fit⟩ := localStep
      have decrease : n*g.period + node.phase < total*g.period + phase := by
        by_cases consumed : n < total
        · have lt := Nat.mul_le_mul_right g.period (show n+1 ≤ total by omega)
          rw [Nat.succ_mul] at lt
          omega
        have same : n = total := by omega
        rcases forward with took | later
        · exact False.elim (consumed (spent.1 took))
        rw [same]
        omega
      have hit := List.find?_some found
      have pc : node.pc = dst := beq_iff_eq.mp hit
      have zero : st.initial g node.pc → i = 0 := by
        intro init
        simp only [pc] at init
        simp only [init, Bool.not_true, Bool.false_or, Bool.and_eq_true, beq_iff_eq] at arrival
        have := start arrival.1
        have := spent.2 (by simpa using arrival.2)
        omega
      have ok := List.all_eq_true.mp valid node (List.mem_of_find?_eq_some found)
      simp only [pc, label, Bool.not_true, Bool.false_or, validNode, Bool.and_eq_true] at ok
      obtain ⟨holds,ex,el,es⟩ := fits_ok ok.1 fit a s
      rw [← ex, ← el, ix, rem] at es holds
      have extra : Holds (withIndex (st.initial g dst) node.facts)
          (slots (.ofNat 32 i) (.ofNat 32 n) (vs.map fun v => v.eval a s)) := by
        unfold withIndex
        split
        · rename_i h
          rw [pc] at zero
          intro fact mem
          rcases List.mem_cons.mp mem with rfl | prior
          · rw [zero h]
            rfl
          · exact holds fact prior
        exact holds
      rw [Trip.run,es]
      unfold wordsAt
      rw [← ex, ← el, ix, rem]
      cases fuel with
      | zero => omega
      | succ k =>
        rw [Network.walk]
        simp only [found, Option.bind_eq_bind, Option.bind_some]
        rw [Trip.transport _ _ _ (machineValue _), low_widen,
          ← Trip.transport _ _ _ (wordValue _), ← specialize_run extra]
        refine verified _ _ _ len n _ _ small (ih k (by omega) n node.phase _ (by omega) (by omega))
          _ _ _ _ _ _ _ ok.2 i n eq (by omega) (by omega) (Nat.le_refl _) (by simp)
          emptyInputs (fun _ _ => rfl) mem ?_ rfl
        simp only [atHeader]
        split
        · rename_i h
          rw [pc] at zero
          rw [zero h]
          rfl
        rfl

theorem restored (g : Network) (mode : Bool) (len : Nat) (high : Nat → Inputs)
    (small : len < 2^32) (plan : Rest) (valid : plan.valid g mode) : EndOK g len high plan := by
  induction plan with
  | result x more => exact observed g len high x more
  | pass st tail ih =>
    simp only [Rest.valid, Bool.and_eq_true] at valid
    intro fuel bound f t ok a s m b ix rem
    simp only [Rest.transition, Bool.and_eq_true] at ok
    have idx : (restart f st.code.initial t).index.eval a s = BitVec.ofNat 32 0 := by
      unfold restart
      dsimp only
      cases t <;> try exact rem
      simp only
      split
      · rfl
      · exact rem
    have edge : accept g st tail g.period false 0 (2^32-1) (restart f st.code.initial t) t := by
      simp only [accept, ok.2, Bool.true_or]
    have proof := stageRun g st tail mode len high small valid.1 (ih valid.2) fuel len g.period a bound (by simp)
      false 0 (2^32-1) _ b t edge 0 len (Nat.zero_add _) (Nat.zero_le _) (by omega) (Nat.le_refl _)
      (by simp) s m idx ix
    have args : f.args a s = slots (.ofNat 32 len) 0 (values f a s) := by
      unfold Frame.args values
      rw [ix, rem]
    simp only [values, restart, pluggedList ok.1, args] at proof
    simp only [Rest.run,values]
    unfold Stage.selected at proof
    split at proof
    · rw [compact_foldWith] at proof
      exact proof
    exact proof

end Ranges
