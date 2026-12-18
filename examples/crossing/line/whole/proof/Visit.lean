-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
import Wide
import Mask
namespace Line.Visit
open ArmBlock Laser.Dispatch Laser.Portable
set_option maxHeartbeats 4500000
set_option maxRecDepth 16000

structure Sample where
  used : Nat
  cap : Nat
  scale : Nat
  limit : Nat
  overflow : Bool

def exactFit : Sample := ⟨0,48,1,1176,false⟩
def large : Sample := ⟨0,48,0x234567,0xa206d128,false⟩
def retry : Sample := ⟨2,52,1,1176,true⟩
def invalid : Sample := ⟨2,1,1,1176,false⟩

def Sample.memory (c : Sample) (p : Nat) : Option Nat :=
  if p % 4 ≠ 0 then none
  else if 4096 ≤ p ∧ p < 4288 then
    some (if c.overflow && p == 4284 then 4294967295 else c.scale * ((p-4096)/4+1))
  else if 8192 ≤ p ∧ p < 8192+4*c.cap then
    some (if c.used = 0 then 7777 else if p = 8192 then 3 else if p = 8196 then 7 else 7777)
  else if p = 10000 then some 777 else if p = 10004 then some 888 else none
def Sample.env (c : Sample) : Env := ⟨64,c.memory,10000⟩
def Sample.args (c : Sample) : State :=
  ⟨fun i => [4096,48,8192,c.cap,c.used,c.limit,10000][i]?.getD 32768,
   fun _ => ⟨1,2,3,4⟩,⟨true,true⟩,none⟩
def Sample.total (c : Sample) (n : Nat) :=
  (if c.used = 2 then 7 else 0) + c.scale * (n*(n+1)/2)
def Sample.records (c : Sample) (n : Nat) : Writes :=
  (List.range n).map fun i => (8192+4*(c.used+i),c.total (i+1))

def pack (n x : Nat) := n*4294967296+x
open ArmBlock.Trace
deriving instance DecidableEq for ArmBlock.Vec

def second : Trace.Test := fun m k s w =>
  decide (k = 60 ∧ w = exactFit.records 24 ∧ s.r 8 = 300 ∧ s.r 16 = 1176) &&
  steps words (Wide.finish words 1 (pack 48 1176) (exactFit.records 48)) 33 m k s w
def first : Trace.Test := fun m k s w =>
  decide (k = 60 ∧ w = [] ∧ s.r 16 = 300) && steps words second 63 m k s w
def started : Trace.Test := fun m k s w =>
  decide (k = 17 ∧ w = [] ∧ s.v 31 = Mask.expected) && steps words first 43 m k s w

theorem twice : steps words started 16 exactFit.env 0 exactFit.args [] = true := by decide +kernel

-- Check the eight-byte caller slot against every write, including a
-- write equal to the old value. Keep both halves observable.
def safe (c : Sample) (w : Writes) :=
  w.all fun pv => decide (8192+4*c.used ≤ pv.1 ∧ pv.1%4 = 0 ∧ pv.1+4 ≤ 8192+4*c.cap)

abbrev layout (c : Sample) :=
  64+4*words.length ≤ 4096 ∧ 4096+4*48 ≤ 8192 ∧ 8192+4*c.cap ≤ 10000

theorem placed (c : Sample) (w : Writes) (l : layout c) (h : safe c w = true) :
    Edit.SlotFor 8 c.env w := by
  refine ⟨by change 10000%8 = 0; decide,by change 10000+8 ≤ 18446744073709551616; decide,?_⟩
  intro p v mem
  have b := of_decide_eq_true (List.all_eq_true.mp h (p,v) mem)
  left
  change 8192+4*c.used ≤ p ∧ p%4 = 0 ∧ p+4 ≤ 8192+4*c.cap at b
  unfold layout at l
  change p+4 ≤ 10000
  omega

def agrees (c : Sample) (count width accepted : Nat) :=
  layout c ∧ safe c (c.records accepted) = true ∧
  Wide.Matches c.env c.args 500 (c.records accepted) (pack count width) ∧
  let m := Wide.publish (Edit.replay c.env (c.records accepted)) (pack count width)
  m.read 10000 = some width ∧ m.read 10004 = some count

theorem sample (c : Sample) (count width accepted : Nat)
    (valid : layout c) (area : safe c (c.records accepted) = true)
    (source : run c.memory 500 (initial c.args.r params 0) program =
      prependWrites (c.records accepted) (.value (pack count width)))
    (write : ∃ pc t, Edit.Runs words c.env 0 c.args (c.records accepted) pc t ∧
        Wide.End words (Edit.replay c.env (c.records accepted)) pc t (pack count width))
    (n : count < 4294967296) (v : width < 4294967296) :
    agrees c count width accepted := by
  refine ⟨valid,area,Wide.connect rfl rfl rfl (placed c _ valid area) (by decide +kernel) source write,?_⟩
  have low : W (pack count width) = width := by unfold W pack; omega
  have high : W (pack count width / 4294967296) = count := by unfold W pack; omega
  simp [Wide.publish,Edit.pairW,Edit.replay,applyWrites,update,Sample.env,low,high]

def CheckedUse (w : Writes) (v : State) :=
  ∃ u, Edit.Runs words (Edit.replay exactFit.env w) 60 v [] 64 u ∧ Mask.Scattered v u

-- Both uses belong to the same execution, with no possible choice
-- of the second memory. The first pass must have written 24 endpoints.
theorem twoVisits :
    agrees exactFit 48 1176 48 ∧
    ∃ a b, Edit.Runs words exactFit.env 0 exactFit.args [] 60 a ∧ CheckedUse [] a ∧
      Edit.Runs words exactFit.env 60 a (exactFit.records 24) 60 b ∧
      CheckedUse (exactFit.records 24) b ∧
      ∃ pc t w, Edit.Runs words (Edit.replay exactFit.env (exactFit.records 24)) 60 b w pc t ∧
        exactFit.records 24 ++ w = exactFit.records 48 ∧
        Wide.End words (Edit.replay exactFit.env (exactFit.records 48)) pc t (pack 48 1176) := by
  obtain ⟨_,start,_,setup,h⟩ := Trace.sound twice
  simp only [started,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,rfl,mask⟩,go⟩ := h
  obtain ⟨_,a,_,one,h⟩ := Trace.sound go
  simp only [first,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,rfl,_⟩,go⟩ := h
  obtain ⟨_,b,_,two,h⟩ := Trace.sound go
  simp only [second,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,rfl,_,_⟩,go⟩ := h
  obtain ⟨pc,t,w,tail,done⟩ := Trace.sound go
  obtain ⟨log,stop⟩ := Wide.endOf done
  have final : Wide.End words (Edit.replay exactFit.env (exactFit.records 48)) pc t
      (pack 48 1176) := by
    rw [← log,Edit.replay_append]
    exact stop
  refine ⟨?_,a,b,setup.thenRun one,Mask.afterEdits mask one,two,
    Mask.afterEdits mask (one.thenRun two),pc,t,w,tail,log,final⟩
  have run := two.thenRun tail
  rw [log] at run
  exact sample _ _ _ _ (by decide +kernel) (by decide +kernel) (by decide +kernel)
    ⟨pc,t,setup.thenRun (one.thenRun run),final⟩ (by decide) (by decide)
#print axioms twoVisits

theorem overflowRetry : agrees retry 49 1135 47 := by
  apply sample
  case write => exact Wide.executed (n:=248) (tail:=1) (by decide +kernel)
  all_goals decide +kernel

theorem fullBytes : agrees large 48 0xa206d128 48 := by
  apply sample
  case write => exact Wide.executed (n:=155) (tail:=1) (by decide +kernel)
  all_goals decide +kernel

theorem badShape : agrees invalid 4294967295 4294967295 0 := by
  apply sample
  case write => exact Wide.executed (n:=4) (tail:=1) (by decide +kernel)
  all_goals decide +kernel
#print axioms overflowRetry
#print axioms fullBytes
#print axioms badShape
end Line.Visit
