import Delivery
namespace Trail
open ArmBlock Laser.Portable
set_option maxHeartbeats 5000000
set_option maxRecDepth 16384

def writer := linked "feed"
def reader := linked "fare"
theorem roles : writer.source = primary ∧ reader.source = other0 ∧ writer.apart reader ∧
    writer.frame.check writer.words = true ∧ reader.frame.check reader.words = true := by
  refine ⟨rfl,rfl,?_,?_,?_⟩ <;> decide +kernel

section Contract
def pack (consumed used : Nat) := consumed*4294967296+used
theorem unpack (c u : Nat) (hc : c<4294967296) (hu : u<4294967296) :
    word (pack c u) = u ∧ pack c u / 4294967296 = c ∧ pack c u < 18446744073709551616 := by
  unfold pack word
  omega

theorem published (e : Env) (c u : Nat) (hc : c<4294967296) (hu : u<4294967296) :
    (Wide.publish e (pack c u)).read e.output = some u ∧
    (Wide.publish e (pack c u)).read (e.output+4) = some c := by
  obtain ⟨lo,hi,_⟩ := unpack c u hc hu
  have h := Wide.cells e (pack c u)
  refine ⟨h.1.trans (congrArg some lo),?_⟩
  rw [hi] at h
  exact h.2.trans (congrArg some (Nat.mod_eq_of_lt hc))

-- A full ordered log preserves every cell with no append, including vacated slots.
theorem noAppend (m : Memory) (w : Writes) (x q : Nat)
    (h : (prependWrites w (.value x)).avoids q) :
    applyWrites m w q = m q := by
  rw [← Edit.replay_result]
  exact Outcome.frame _ _ h

def lastAt (q : Nat) : Writes → Option Nat
  | [] => none
  | (p,v)::rest => match lastAt q rest with
    | some x => some x
    | none => if q=p then some v else none

theorem lastAppend (m : Memory) (w : Writes) (q : Nat) :
    applyWrites m w q = match lastAt q w with | some v => some v | none => m q := by
  induction w generalizing m with
  | nil => rfl
  | cons pv rest ih =>
    obtain ⟨p,v⟩ := pv
    rw [applyWrites,ih]
    cases e : lastAt q rest with
    | some x => simp [lastAt,e]
    | none => simp [lastAt,e,update]; split <;> simp_all

theorem confinement {base cap w} (h : Wide.inside base cap w = true) (q x : Nat)
    (away : q<base ∨ base+4*cap≤q) (m : Memory) :
    applyWrites m w q = m q :=
  noAppend m w x q (Wide.outside h q away x)

theorem resultLoan {base cap w} (e : Env) (h : Wide.inside base cap w = true)
    (align : e.output%8=0) (extent : e.output+8≤18446744073709551616)
    (apart : base+4*cap≤e.output ∨ e.output+8≤base) : Edit.SlotFor 8 e w :=
  Wide.slot e h align extent apart

-- Identity encoding needs no adjacency or monotonicity invariant.
def Ready (cap used : Nat) (m : Memory) (base : Nat) :=
  cap≤1048576 ∧ used≤cap ∧ ∀ j, j<used → ∃ x, m (base+4*j)=some x

theorem shorter {cap used m base} (h : Ready cap used m base) (n : Nat) (hn : n≤used) :
    Ready cap n m base :=
  ⟨h.1,Nat.le_trans hn h.2.1,fun j hj => h.2.2 j (Nat.lt_of_lt_of_le hj hn)⟩

end Contract

-- Only initialized input and storage cells have readable values here.
def memory : Memory := fun p => match p with
  | 4096 => some 8 | 4100 => some 9 | 4104 => some 10
  | 4108 => some 10 | 4112 => some 7 | 4116 => some 4
  | 8192 => some 111 | 8196 => some 222 | 8200 => some 333
  | _ => none

def env : Env := ⟨writer.origin,memory,12288⟩
def args : State :=
  ⟨fun i => [4096,18446744069414584326,8192,18446744069414584323,18446744069414584320,12288][i]?.getD 777,
   fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩
def log : Writes := [(8192,8),(8196,9),(8200,10),(8200,7)]
def answer := pack 5 3

theorem sampleSource : run env.read 160 (initial args.r writer.source.params 0) writer.source.body =
    prependWrites log (.value answer) := by decide +kernel

theorem sampleMachine : Wide.checkWith (fun _ => true) writer.words answer log env 0 args [] = true := by
  decide +kernel

theorem sample : Wide.Matches writer.source writer.words writer.frame (fun _ => True)
    env args 160 log answer := by
  apply Wide.connect
  · rfl
  · rfl
  · rfl
  · apply resultLoan (base:=8192) (cap:=3) env <;> decide +kernel
  · exact roles.2.2.2.1
  · exact sampleSource
  · simpa using (Wide.executedWith sampleMachine)


-- Feed's actual published memory is handed directly to fare.
def fareEnv : Env := ⟨reader.origin,(Wide.publish (Edit.replay env log) answer).read,12304⟩
def fareArgs : State :=
  ⟨fun i => [8192,18446744069414584323,18446744069414584323,12304][i]?.getD 777,
   fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩

theorem fareSource : run fareEnv.read 60 (initial fareArgs.r reader.source.params 0)
    reader.source.body = .value 27 := by decide +kernel

theorem fareChecked : Trace.seek reader.words Wide.exit (Wide.returned reader.words 27)
    128 true fareEnv 0 fareArgs [] = true := by decide +kernel

theorem fareMachine : ∃ pc t, Edit.Runs reader.words fareEnv 0 fareArgs [] pc t ∧
    fetch reader.words pc = some .ret ∧ t.r 0=0 ∧ t.result=some 27 ∧
    reader.frame.kept fareArgs t := by
  obtain ⟨pc,t,w,r,last⟩ := Trace.sound fareChecked
  simp only [Wide.returned,List.nil_append,decide_eq_true_eq] at last
  obtain ⟨rfl,ret,status,result⟩ := last
  exact ⟨pc,t,r.run,ret,status,result,Edit.preserved roles.2.2.2.2 r.run⟩

-- A second real call consumes two removals with no storage write at all.
def resumeEnv : Env := ⟨writer.origin,update (update fareEnv.read 4096 7) 4100 9,12288⟩
def resumeArgs : State :=
  ⟨fun i => [4096,18446744069414584322,8192,18446744069414584323,18446744069414584323,12288][i]?.getD 777,
   fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩
def resumeAnswer := pack 2 1

theorem resumeSource : run resumeEnv.read 80 (initial resumeArgs.r writer.source.params 0)
    writer.source.body = .value resumeAnswer := by decide +kernel

theorem resumeMachine : Wide.checkWith (fun _ => true) writer.words resumeAnswer []
    resumeEnv 0 resumeArgs [] = true := by decide +kernel

theorem vacated : resumeEnv.read 8196 = some 9 ∧ resumeEnv.read 8200 = some 7 := by decide +kernel

-- Guard failure has no readable memory and cannot perform a storage edit.
def invalidEnv : Env := ⟨writer.origin,(fun _ => none),12288⟩
def invalidArgs : State :=
  ⟨fun i => [0,0,8192,3,4,12288][i]?.getD 777,fun _ => ⟨1,2,3,4⟩,⟨true,false⟩,none⟩
theorem invalidSource : run invalidEnv.read 5 (initial invalidArgs.r writer.source.params 0)
    writer.source.body = .value 18446744073709551615 := by decide +kernel

theorem invalidMachine : Wide.checkWith (fun _ => true) writer.words 18446744073709551615 []
    invalidEnv 0 invalidArgs [] = true := by decide +kernel

-- Facts that can be reused for any caller certificate, regardless of budget.
theorem callerReturns {e s budget w x post}
    (h : Wide.Matches writer.source writer.words writer.frame post e s budget w x) :
    Returns e.read (initial s.r writer.source.params 0) writer.source.body x
      (Edit.replay e w).read := h.2.2.2.2.2.2.1

#print axioms fareMachine
#print axioms roles
#print axioms shorter
#print axioms sample
end Trail
