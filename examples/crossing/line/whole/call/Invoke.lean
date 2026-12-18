-- @ref LLP 0049.019.007#revised-experiment
import Storage
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

def save : List CallOp := [.push 32,.frame,.spill false 3 7 16]

def setupOps (reload clear : Bool) : List CallOp :=
  (if clear then [.move 8 0] else []) ++
  [.spill true 1 3 16,.pop 32,.move 0 2,
    if reload then .load 2 6 4 else .shift 2 8 32,.offset 4 6 8]

def schedule (reload clear : Bool) :=
  save ++ [.branch true writer.symbol] ++ setupOps reload clear ++ [.branch false mainEntry.symbol]

variable {c : Case} {q : Fin 4294967296} {mark base : Nat} {s u : State}

def sourceCpu (c : Case) (s : State) (base mark : Nat) : Cpu :=
  ⟨s,original c mark,base+32,none⟩

def saved (s : State) : Saved :=
  ⟨32,s.r 29,s.r 30,update (update (fun _ => none) 16 (W (s.r 3))) 20 (W (s.r 7))⟩

def before (c : Case) (s : State) (base mark : Nat) : Cpu :=
  ⟨s.set 29 base,original c mark,base,some (saved s)⟩

theorem spill (aligned : base%16 = 0) :
    Link.segment base (sourceCpu c s base mark) save = some (before c s base mark) := by
  have a : (base+32)%16 = 0 := by omega
  simp [save,Link.segment,localStep,sourceCpu,a,guard,before,saved,Cpu.set,State.set]

def pass (c : Case) (q : Fin 4294967296) (s u : State) (base mark : Nat) : Cpu :=
  ⟨{u with result := none},marked mark (view c q).env.read,base,some (saved s)⟩

def arranged (s u : State) (n : Nat) :=
  let r := (({u with result := none} : State).set 1 (W (s.r 3))).set 3 (W (s.r 7))
  (((r.set 29 (s.r 29)).set 30 (s.r 30)).set 0 8192).set 2 n |>.set 4 10008

def second (c : Case) (q : Fin 4294967296) (s u : State) (base mark : Nat) : Cpu :=
  ⟨arranged s u (view c q).n,marked mark (view c q).env.read,base+32,none⟩

def overwritten (clear : Bool) (u : State) := if clear then u.set 8 (X (u.r 0)) else u

-- For a reload the postcondition on x8 is completely unnecessary.
theorem arrange {reload clear : Bool} (line : u.r 2 = 8192) (out : u.r 6 = 10000)
    (hi : (view c q).env.read 10004 = some (view c q).n)
    (forward : reload = false → X ((overwritten clear u).r 8) = value c) :
    Link.segment base (pass c q s u base mark) (setupOps reload clear) =
      some (second c q s (overwritten clear u) base mark) := by
  have read : (marked mark (view c q).env.read) 10004 = some (view c q).n := by
    simp [marked,hi]
  have n : W (view c q).n = (view c q).n := Nat.mod_eq_of_lt (view c q).used32
  have count : value c / 4294967296 = (view c q).n := by
    change _ = Wide.high (edited (input c) 10000 (logFor c)) (value c)
    rw [Wide.decoded]
    cases c <;> decide +kernel
  cases reload
  · have reg := forward rfl
    have bound : value c % 18446744073709551616 = value c := by cases c <;> decide
    cases clear <;> simp [overwritten,State.set,X] at reg <;>
      simp [Link.segment,localStep,setupOps,pass,saved,Cpu.set,State.set,update,overwritten,
        guard,line,reg,bound,count,second,arranged,out,X]
  · cases clear <;>
      simp [Link.segment,localStep,setupOps,pass,saved,Cpu.set,State.set,update,overwritten,
        guard,line,read,n,second,arranged,out,X]

theorem arguments (a : readyFor c s) (pos : W (s.r 7) = q.val) (r : State) :
    Search.Args (view c q) (arranged s r (view c q).n) := by
  refine ⟨rfl,?_,?_,?_,rfl,rfl⟩
  · change W (W (s.r 3)) = (input c).cap
    exact (Nat.mod_mod _ _).trans a.1.cap
  · exact Nat.mod_eq_of_lt (view c q).used32
  · exact (Nat.mod_mod _ _).trans pos
end Line.Edit.Joint
