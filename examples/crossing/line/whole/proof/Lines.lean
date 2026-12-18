-- @ref LLP 0049.019.006#cross-the-slot
import Joint
import Sample
namespace Line.Edit.Joint
open ArmBlock Laser.Portable Visit
set_option maxRecDepth 16384
set_option maxHeartbeats 4800000

inductive Case | exact | large | retry | invalid

def data : Case → Sample
  | .exact => exactFit
  | .large => Visit.large
  | .retry => Visit.retry
  | .invalid => Visit.invalid

def old := fun j : Nat => if j = 0 then 3 else 4

def input (c : Case) : Search.Input where
  env := ⟨mainEntry.origin,(data c).memory,10008⟩
  base := 8192
  cap := (data c).cap
  n := (data c).used
  x := 0
  a := old
  e := total old
  cap32 := by cases c <;> decide
  used32 := by cases c <;> decide
  pos32 := by decide
  origin := by cases c <;> decide +kernel
  aligned := by cases c <;> decide +kernel
  extent := by cases c <;> decide
  slot := by cases c <;> decide
  apart := by cases c <;> decide

def batch (c : Case) : Batch (input c) where
  src := 4096
  len := 48
  adv := fun j => if (data c).overflow && j == 47 then 4294967295 else (data c).scale * (j+1)
  limit := (data c).limit
  len32 := by decide
  limit32 := by cases c <;> decide
  align := by decide
  extent := by decide
  codeLine := by cases c <;> decide +kernel
  codeInput := by cases c <;> decide +kernel
  codeSlot := by cases c <;> decide +kernel
  slot := by cases c <;> decide
  separate := by cases c <;> decide

theorem pre (c : Case) (good : (input c).ok) :
    Search.Ready (input c) ∧ (batch c).loaded (input c).env.read := by
  refine ⟨⟨good,fun _ _ => rfl,by cases c <;> decide,?_⟩,?_⟩
  · intro j hj
    cases c
    · exact False.elim (Nat.not_lt_zero j hj)
    · exact False.elim (Nat.not_lt_zero j hj)
    · change j < 2 at hj
      obtain rfl | rfl : j = 0 ∨ j = 1 := by omega
      all_goals rfl
    · exact False.elim ((by decide : ¬(input .invalid).ok) good)
  · let b := batch c
    have loaded : (List.range b.len).all (fun j =>
        decide ((input c).env.read (b.src + 4*j) = some (b.adv j) ∧ b.adv j < 4294967296)) = true := by
      unfold b
      cases c <;> decide +kernel
    exact fun j bound => of_decide_eq_true (List.all_eq_true.mp loaded j (List.mem_range.mpr bound))

theorem placed (c : Case) : Layout (batch c) 10000 := by
  constructor <;> (try unfold separate) <;> cases c <;> decide +kernel

theorem args (c : Case) : Start (batch c) (data c).args.r := by
  constructor <;> cases c <;> rfl

def tested (c : Case) (n x : Nat) :=
  Connected (batch c) 10000 (data c).args ((data c).records n) x

theorem reached (c : Case) (n x : Nat)
    (area : Wide.inside 8192 (data c).cap ((data c).records n) = true)
    (source : execute (batch c) (data c).args.r = prependWrites ((data c).records n) (.value x))
    (machine : Wide.checkWith (forwarded x) writer.words x ((data c).records n)
      (start (input c) 10000) 0 (data c).args [] = true) :
    tested c n x :=
  join ⟨placed c,args c,rfl,rfl,pre c,area,source,Wide.executedWith machine⟩

theorem full : tested .exact 48 (Visit.pack 48 1176) := by
  apply reached <;> decide +kernel

theorem scaled : tested .large 48 (Visit.pack 48 0xa206d128) := by
  apply reached <;> decide +kernel

theorem resumed : tested .retry 47 (Visit.pack 49 1135) := by
  apply reached <;> decide +kernel

theorem rejected : tested .invalid 0 18446744073709551615 := by
  apply reached <;> decide +kernel

#print axioms full
#print axioms scaled
#print axioms resumed
#print axioms rejected
end Line.Edit.Joint
