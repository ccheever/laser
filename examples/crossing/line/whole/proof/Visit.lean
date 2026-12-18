-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
-- @ref LLP 0049.019.005#first-eligible-visit
import Sample
import Mask
namespace Line.Visit
open ArmBlock Laser.Dispatch Laser.Portable
set_option maxHeartbeats 4500000
set_option maxRecDepth 16000

open ArmBlock.Trace
deriving instance DecidableEq for ArmBlock.Vec

-- Do not pass the loop on the way to setup, or accept a third
-- visit to the consumer on the way to publishing the answer.
def beforeLoop : Cut := fun k _ => k == Mask.setup || k == Mask.header || k == Mask.useMask
def lastCut : Cut := fun k op => k == Mask.useMask || Wide.publication k op

def second : Trace.Test := fun m k s w =>
  decide (w = exactFit.records 24 ∧ s.r 8 = 300 ∧ s.r 16 = 1176) &&
  seek words lastCut (Wide.finish words (pack 48 1176) (exactFit.records 48))
    (words.length+1) false m k s w
def first : Trace.Test := fun m k s w =>
  decide (w = [] ∧ s.r 16 = 300) && visit words Mask.useMask second m k s w
def setupBlock : Trace.Test := fun m k s w =>
  decide (k = Mask.setup ∧ w = []) &&
    match segment m k s Mask.build with
    | none => false
    | some t => visit words Mask.useMask first m Mask.header t w

def checkBoth := seek words beforeLoop setupBlock (words.length+1) true
  exactFit.env 0 exactFit.args []
theorem twice : checkBoth = true := by decide +kernel

-- One full block reaches the site. It cannot count as two visits.
def single := { exactFit with cap := 24 }
def accept : Trace.Test := fun _ _ _ _ => true
example : visit words Mask.useMask accept single.env 0 single.args [] = true ∧
    visit words Mask.useMask (visit words Mask.useMask accept) single.env 0 single.args [] = false :=
  by decide +kernel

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
  Wide.Matches primary words Wide.frame (fun _ => True) c.env c.args 500 (c.records accepted) (pack count width) ∧
  let m := published c accepted count width
  m.read 10000 = some width ∧ m.read 10004 = some count

theorem sample (c : Sample) (count width accepted : Nat)
    (valid : layout c) (area : safe c (c.records accepted) = true)
    (source : run c.memory 500 (initial c.args.r params 0) program =
      prependWrites (c.records accepted) (.value (pack count width)))
    (write : ∃ pc t, Edit.Runs words c.env 0 c.args (c.records accepted) pc t ∧
        Wide.End words (Edit.replay c.env (c.records accepted)) pc t (pack count width))
    (n : count < 4294967296) (v : width < 4294967296) :
    agrees c count width accepted := by
  refine ⟨valid,area,Wide.connect primary words Wide.frame (fun _ => True) rfl rfl rfl (placed c _ valid area) (by decide +kernel) source write,?_⟩
  have low : W (pack count width) = width := by unfold W pack; omega
  have high : W (pack count width / 4294967296) = count := by unfold W pack; omega
  simp [published,Wide.publish,Edit.pairW,Edit.replay,applyWrites,update,Sample.env,low,high]

-- The continuation begins in exactly the state the four lookups
-- produced. Its writes therefore belong to this execution.
def CheckedUse (e : Env) (v : State) (log : Writes) (last : Nat) (t : State) :=
  ∃ u, Edit.Runs words e Mask.useMask v [] Mask.after u ∧ Mask.Scattered v u ∧
    Edit.Runs words e Mask.after u log last t

theorem used {e s w v stop ready log last t}
    (mask : s.v 31 = Mask.expected)
    (run : Edit.Runs words e Mask.header s w Mask.useMask v)
    (next : First words stop ready (Edit.replay e w) Mask.useMask v log last t)
    (through : passes stop ready Mask.useMask Mask.lookups = true) :
    CheckedUse (Edit.replay e w) v log last t := by
  obtain ⟨u,steps,post,segment⟩ := Mask.afterEdits mask run
  have rest := next.split Mask.code segment through
  rw [Mask.length] at rest
  exact ⟨u,steps,post,rest⟩

-- Both visits are strict first arrivals. Each has its own verified
-- continuation, including the same edit log used for source agreement.
theorem twoVisits :
    agrees exactFit 48 1176 48 ∧
    Mask.Located ∧ ∃ atSetup start a b,
      First words beforeLoop true exactFit.env 0 exactFit.args [] Mask.setup atSetup ∧
      Edit.Runs words exactFit.env Mask.setup atSetup [] Mask.header start ∧
      start.v 31 = Mask.expected ∧
      First words (label Mask.useMask) false exactFit.env Mask.header start [] Mask.useMask a ∧
      First words (label Mask.useMask) false exactFit.env Mask.useMask a
        (exactFit.records 24) Mask.useMask b ∧
      CheckedUse exactFit.env a (exactFit.records 24) Mask.useMask b ∧
      ∃ pc t w,
        First words lastCut false (Edit.replay exactFit.env (exactFit.records 24))
          Mask.useMask b w pc t ∧
        CheckedUse (Edit.replay exactFit.env (exactFit.records 24)) b w pc t ∧
        exactFit.records 24 ++ w = exactFit.records 48 ∧
        Wide.End words (Edit.replay exactFit.env (exactFit.records 48)) pc t (pack 48 1176) := by
  obtain ⟨_,atSetup,_,initial,h⟩ := Trace.sound twice
  simp only [setupBlock,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,rfl⟩,go⟩ := h
  obtain ⟨start,setup,mask,built⟩ := Mask.pattern exactFit.env atSetup
  change (match segment exactFit.env Mask.setup atSetup Mask.build with
    | none => false
    | some t => visit words Mask.useMask first exactFit.env Mask.header t []) = true at go
  rw [built] at go
  dsimp only at go
  obtain ⟨a,_,one,h⟩ := visited go
  simp only [first,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,_⟩,go⟩ := h
  obtain ⟨b,_,two,h⟩ := visited go
  simp only [second,List.nil_append,Bool.and_eq_true,decide_eq_true_eq] at h
  obtain ⟨⟨rfl,_,_⟩,go⟩ := h
  obtain ⟨pc,t,w,tail,done⟩ := Trace.sound go
  obtain ⟨log,stop⟩ := Wide.endOf done
  have final : Wide.End words (Edit.replay exactFit.env (exactFit.records 48)) pc t
      (pack 48 1176) := by
    rw [← log,Edit.replay_append]
    exact stop
  refine ⟨?_,Mask.layout,atSetup,start,a,b,initial,Edit.pureRun setup,mask,one,two,
    used mask one.run two (by decide +kernel),pc,t,w,tail,
    used mask (one.run.thenRun two.run) tail (by decide +kernel),log,final⟩
  have run := two.run.thenRun tail.run
  rw [log] at run
  exact sample _ _ _ _ (by decide +kernel) (by decide +kernel) (by decide +kernel)
    ⟨pc,t,initial.run.thenRun ((Edit.pureRun setup).thenRun (one.run.thenRun run)),final⟩ (by decide) (by decide)
#print axioms twoVisits

theorem overflowRetry : agrees retry 49 1135 47 := by
  apply sample
  case write => exact Wide.executed (by decide +kernel)
  all_goals decide +kernel

theorem fullBytes : agrees large 48 0xa206d128 48 := by
  apply sample
  case write => exact Wide.executed (by decide +kernel)
  all_goals decide +kernel

theorem badShape : agrees invalid 4294967295 4294967295 0 := by
  apply sample
  case write => exact Wide.executed (by decide +kernel)
  all_goals decide +kernel
#print axioms overflowRetry
#print axioms fullBytes
#print axioms badShape
end Line.Visit
