-- @ref LLP 0049.017.014#grouped-updates
import Choice

namespace Flow
open Route Lap Rows Groups Scatter

theorem trans {r s t} (one : Keep r s) (two : Keep s t) : Keep r t :=
  fun i h => (two i h).trans (one i h)

-- Tail.Run remembers final memory. Recover the registers needed
-- to take a real return edge from that same execution.
inductive Ends (pc : Nat) (step : Step) : Regs → Memory → Regs → Memory → Prop
  | last {r m t} :
    step r m = some (.done t (BitVec.ofNat 64 (pc+36)) (effect (project r) m)) →
    Ends pc step r m t (effect (project r) m).mem
  | next {r t out m final} :
    step r m = some (.done t (BitVec.ofNat 64 pc) (effect (project r) m)) →
    Ends pc step t (effect (project r) m).mem out final → Ends pc step r m out final

theorem saved {step pc r m n final} (rule : Tail.Rule step pc)
    (path : Tail.Run pc step r m n final) :
    ∃ out, Ends pc step r m out final ∧ Keep r out := by
  have one {r m t dest} (ok : Rights (project r) m) (index : low (r 9) = r 9)
      (more : r 9 < low (r 1))
      (edge : step r m = some (.done t dest (effect (project r) m))) : Keep r t := by
    rw [rule _ _ ok index more] at edge
    unfold tailResult at edge
    rw [←(Outcome.done.inj (Option.some.inj edge)).1]
    intro i h
    simp [change,show i ≠ 9 by omega,show i ≠ 10 by omega,show i ≠ 11 by omega]
  induction path with
  | last ok index more edge _ _ => exact ⟨_,.last edge,one ok index more edge⟩
  | next ok index more edge _ _ ih =>
    obtain ⟨_,run,keep⟩ := ih
    exact ⟨_,.next edge run,trans (one ok index more edge) keep⟩

def Exit (a : Image) (setup step : Step) (r : Regs) (m : Memory) (t : Regs) (final : Memory) :=
  AtExit (a.pc 91) setup step r m final ∧
    ((setup r m = jump a 100 r m ∧ t = r) ∨
     (setup r m = jump a 91 (Tail.seed r) m ∧ Ends (a.pc 91) step (Tail.seed r) m t final))

theorem finish {a : Image} {setup step r m final} (rule : Tail.Rule step (a.pc 91))
    (exit : AtExit (a.pc 91) setup step r m final) :
    ∃ t, Exit a setup step r m t final ∧ Keep r t := by
  have path := exit
  unfold AtExit at path
  dsimp only at path
  split at path
  · refine ⟨_,⟨exit,.inl ⟨?_,rfl⟩⟩,fun _ _ => rfl⟩
    have pc : a.pc 100 = a.pc 91 + 36 := by simp [Image.pc,Nat.add_assoc]
    rw [jump,pc]
    exact path.1
  · obtain ⟨t,run,keep⟩ := saved rule path.2
    refine ⟨_,⟨exit,.inr ⟨path.1,run⟩⟩,trans ?_ keep⟩
    intro i h
    simp [Tail.seed,change,show i ≠ 8 by omega,show i ≠ 9 by omega]

end Flow

namespace Flow
open Route Lap Rows Groups Scatter Choice

inductive Path (a : Image) (setup step : Step) (r : Regs) (m : Memory) :
    Regs → Memory → Nat → Prop
  | empty : dispatch a r m = jump a 100 r m → Path a setup step r m r m 100
  | uniform :
    dispatch a r m = jump a 7 (Choice.compare r) m →
    Within (r 2) (low (r 3)) (address r) →
    a.block 7 4 [11] (Choice.compare r) m =
      Segment.endAt (a.pc 11) (done (Choice.compare r) m) (effects r m) →
    Path a setup step r m (done (Choice.compare r) m) (output r m) 11
  | small {t final} :
    dispatch a r m = jump a 87 r m →
    Exit a setup step r m t final → Path a setup step r m t final 100
  | many {s u mid t final} :
    dispatch a r m = jump a 30 s m →
    Through a s m u mid →
    Exit a setup step u mid t final → Path a setup step r m t final 100

structure Rules (a : Image) (setup step : Step) : Prop where
  groups : Groups.Checked a
  cases : Choice.Checked a
  start : ∀ r m, setup r m = some (Tail.start (a.pc 91) r m)
  tail : Tail.Rule step (a.pc 91)

def Open (a : Image) (r : Regs) (m : Memory) :=
  Pending r ∧ dispatch a r m = jump a 22 (Choice.compare r) m

def Full (a : Image) (setup step : Step) (r : Regs) (m : Memory)
    (t : Regs) (final : Memory) (pc : Nat) :=
  Path a setup step r m t final pc ∧ Keep r t ∧
    Result (projectTargets r m) 0 (low (r 1)).toNat m final

theorem check {a : Image} {setup step other : Step} (rules : Rules a setup step)
    (second : ∀ r m, other r m = some (Lap.law r m))
    {r m} (input : Input r m) :
    Open a r m ∨ ∃ t final pc, Full a setup step r m t final pc := by
  cases Choice.select rules.cases input with
  | pending edge unresolved => exact .inl ⟨unresolved,edge⟩
  | empty edge zero =>
    refine .inr ⟨_,_,_,.empty edge,fun _ _ => rfl,?_⟩
    rw [zero]
    intro a
    rfl
  | equal edge large same =>
    obtain ⟨inside,result⟩ := Choice.uniform input large same
    refine .inr ⟨_,_,_,.uniform edge inside (rules.cases.uniform _ _),?_,result⟩
    intro i h
    simp [done,Choice.compare,change,show i ≠ 8 by omega,show i ≠ 10 by omega]
  | small edge few =>
    have agrees := Scatter.ungrouped rules.start rules.tail (step:=step)
      second
      (o:=r) ⟨rfl,rfl,rfl,rfl⟩ input.ok few
    obtain ⟨_,final,_,_,_,_,_,exit,result,_⟩ := agrees
    obtain ⟨t,ret,keep⟩ := finish (a:=a) rules.tail exit
    exact .inr ⟨_,_,_,.small edge ret,keep,result⟩
  | @many s edge same many =>
    have live : Segment.Live r s := fun d h => same _ (by omega)
    rw [←live 1 (by decide)] at many
    obtain ⟨u,mid,groups,stay,part⟩ := Groups.through rules.groups (Segment.live live input.ok) many
    have before := trans same stay
    have pinned : Segment.Live r u := fun d h => before _ (by omega)
    rw [Segment.targets live,live 1 (by decide)] at part
    have done := Scatter.through rules.start rules.tail second
      (o:=u) ⟨rfl,rfl,rfl,rfl⟩ (Segment.live pinned input.ok)
      (mid:=mid) (by rw [Segment.targets pinned,pinned 1 (by decide)];exact part)
    obtain ⟨_,final,_,_,_,_,_,exit,result,_⟩ := done
    obtain ⟨t,ret,keep⟩ := finish (a:=a) rules.tail exit
    rw [Segment.targets pinned,pinned 1 (by decide)] at result
    exact .inr ⟨_,_,_,.many edge groups ret,trans before keep,result⟩

end Flow
