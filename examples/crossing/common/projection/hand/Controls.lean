-- @ref LLP 0049.017.014#chunk-contracts
import Access

namespace Controls
open Route Rows Lap Handoff Binding
set_option maxRecDepth 16000

-- Only the interpreted word list changes. The resulting text is
-- checked against P's archived digest before proof replay.
def altered (a : Image) : Image :=
  {a with words:=a.words.set 78 (a.words[78]?.getD 0+3)}

def input (credit : Word) : State :=
  {r := fun i => match i with
   | 0 | 2 => 11
   | 1 => 19
   | 3 => 3
   | 6 => 8
   | 7 => credit
   | 30 => 140
   | 31 => 4096
   | _ => 0}

def initial : View := ⟨fun _ => 123,[]⟩

def fee (a : Image) (b : Sites) (s : State) :=
  (arrive a b s initial 24).map (fun q => q.s.r 3)

def snapshot (a : Image) (b : Sites) (credit : Word) := do
  let (t,lr,v) ← invoke a b 24 (input credit) initial 6
  let frame := (List.range 12).map fun i => v.mem (4048+BitVec.ofNat 64 (4*i))
  return (t.r 0,lr,(List.range 32).map t.r,frame)

def hidden (a : Image) (b : Sites) :=
  fee a b (input 2) == some 3 && fee (altered a) b (input 2) == some 8 &&
  (snapshot a b 2).map Prod.fst == some 2 &&
  snapshot a b 2 == snapshot (altered a) b 2 &&
  (snapshot a b 5).map Prod.fst == some (BitVec.ofNat 64 (2*2^32+2)) &&
  (snapshot (altered a) b 5).map Prod.fst == some 5

theorem refused {a b} (l : Layout) (h : fee a b (input 2) = some 8) :
    ¬ Hands a b l := by
  intro sent
  obtain ⟨q,hit,_,_,_,fields,_⟩ := sent (input 2) initial 24
  have e : fee a b (input 2) = some 3 := by
    rw [fee,hit,Option.map_some]
    exact congrArg some (fields 3 (by decide))
  rw [e] at h
  contradiction

-- Replay additional private edits from the P matrix. The new load
-- shifts the cut but leaves all PC-relative destinations in range.
def pad (a : Image) (l : Layout) : Image :=
  let i := 75+l.count
  {a with words:=a.words.take i ++ [0xb94027e8] ++ a.words.drop i}

def shifted (b : Sites) : Sites :=
  {b with call:=b.call+4, entry:=b.entry+4, leaf:=b.leaf+4, before:=b.before+1}

def edit (a : Image) (i w : Nat) : Image := {a with words:=a.words.set i w}

def redirect (a : Image) (b : Sites) :=
  let i := if b.after = 0 then b.call/4 else b.entry/4+9
  edit a i (a.words[i]?.getD 0+1)

def wrongRead (a : Image) (b : Sites) (l : Layout) :=
  let i := (if b.after = 0 then b.call/4 else b.entry/4+9) - l.count + 3
  edit a i (a.words[i]?.getD 0+3072)

def readLog (a : Image) (b : Sites) := do
  let q ← arrive a b (input 2) initial 24
  return q.data.events

-- Exact history is stronger than the private read policy.
theorem unexpected {a b} (l : Layout)
    (h : readLog a b ≠ some (passed (input 2).r l initial).events) :
    ¬ Hands a b l := by
  intro sent
  obtain ⟨q,hit,_,_,_,_,_,data⟩ := sent (input 2) initial 24
  apply h
  rw [readLog,hit]; simp [data]

def corrupt (a : Image) (b : Sites) := edit a (b.call/4+3) 0x2a0803f3

theorem clobber {a b} (l : Layout)
    (h : (invoke a b 24 (input 2) initial 6).map (fun t => t.1.r 19) = some 3) :
    ¬ Correct a b l := by
  intro ok
  obtain ⟨t,run,_,_,_,_,saved⟩ := (ok (input 2) initial 0 0).2
  have e : t.r 19 = 0 := saved 19 (by decide) (by decide)
  rw [run,Option.map_some] at h
  change some (t.r 19) = some 3 at h
  rw [e] at h
  contradiction

def edgeCases (a : Image) (b : Sites) (l : Layout) :=
  let extra := pad a l
  let cuts := shifted b
  let wrongSP := edit a 72 0xd10103ff
  let broken := edit a (b.call/4+4) 0xf94013fe
  let trial := ((input 2).set 30 0xabcd000012345678).set 3 0xffff000000000003
  let back := fun image => (invoke image b 24 trial initial 6).map (fun t => t.2.1)
  let check := fun image => (arrive image b trial initial 24).map fun q => q.s.r 31
  fee extra cuts (input 2) == some 3 &&
  snapshot extra cuts 2 == snapshot a b 2 &&
  ((readLog extra cuts).getD []).contains (.read (4048+36) 123) &&
  ((Walking.code (redirect a b)).lookup b.call |>.bind (Handoff.parse b.call)) ==
    some (.call (if b.after = 0 then (b.entry : Int)+4 else (b.entry : Int))) &&
  (b.after == 0 || (arrive (redirect a b) b (input 2) initial 24).isNone) &&
  back a == some 0xabcd000012345678 && back broken != back a &&
  check a == some 4048 && check wrongSP == some 4032

theorem missed {a b} (l : Layout)
    (h : ((Walking.code a).lookup b.call).bind (Handoff.parse b.call) ≠ some (.call b.entry) ∨
      arrive a b (input 2) initial 24 = none) : ¬ Proof a b l := by
  intro proof
  cases h with
  | inl e => exact e proof.ok.site.fetch
  | inr e =>
    obtain ⟨_,hit,_⟩ := proof.hands (input 2) initial 24
    rw [e] at hit
    contradiction

def safeBase (sp : Word) :=
  let r := ((input 2).set 31 sp).r
  @decide (Access.fits (bottom r)) (by unfold Access.fits;  infer_instance)

def checkPrice (values : List Nat) (tag balance : Nat) :=
  price (fun i => values[i]?.getD 0) == (tag,balance)

def narrow : Bool :=
  let t := {initial with mem:=fun _ => 0xdeadbeef00000007}
  let s := input 2
  let key := fun r => (execute [(0,0xb94003e3)] (Pause.before policy [4]) 2 0 s r)
  (key t).map (fun x => x.s.r 3) == some 7 &&
  (key t).map (fun x => x.data.events) == some [.read 4096 7]

-- Only this control starts with an empty log. Production of the
-- positive certificate uses the caller's full incoming history.
def allowed (sp : Word) (bytes : Nat) : List Handoff.Op → Bool
  | [] => true
  | .write p _ :: tail => decide ((p-sp).toNat%4 = 0 ∧ (p-sp).toNat+4 ≤ bytes) &&
      allowed sp bytes tail
  | .read p v :: tail => decide ((p-sp).toNat%4 = 0 ∧ (p-sp).toNat+4 ≤ bytes) &&
      decide (Access.latest p tail = some v) && allowed sp bytes tail

theorem check (sp bytes events) :
    allowed sp bytes events = true ↔ Access.permits sp bytes events := by
  induction events with
  | nil => simp [allowed,Access.permits]
  | cons e tail ih =>
    cases e <;> simp [allowed,Access.permits,Access.localCell,ih,and_assoc]

def observed (a : Image) (b : Sites) : Prop :=
  ∃ log, readLog a b = some log ∧ Access.permits 4048 48 log

def verdict (a : Image) (b : Sites) :=
  (readLog a b).map (allowed 4048 48)

theorem correct (a b) : verdict a b = some true ↔ observed a b := by
  unfold observed verdict
  cases readLog a b <;> simp [check]

def inserted (a : Image) (l : Layout) (w : Nat) := edit (pad a l) (75+l.count) w
def reread (a : Image) (l : Layout) := inserted a l 0xb94023e8

theorem differentiate {a b l}
    (bad : verdict (pad a l) (shifted b) = some false)
    (good : verdict (reread a l) (shifted b) = some true)
    (longer : readLog (reread a l) (shifted b) ≠ some (passed (input 2).r l initial).events) :
    ¬ observed (pad a l) (shifted b) ∧ observed (reread a l) (shifted b) ∧
    ¬ Hands (reread a l) (shifted b) l := by
  refine ⟨?_,(correct _ _).mp good,unexpected l longer⟩
  intro h
  have e := (correct _ _).mpr h
  rw [bad] at e
  contradiction

-- A 32-bit store overlapping a wide save has different meanings
-- in the two models. Preserve the disagreement as a negative test.
def overlap (a : Image) (b : Sites) (l : Layout) :=
  let trial := (input 2).set 30 0xabcd000012345678
  let saved := Exchange.project (trial.set 31 4048) (fun _ => 0)
  let effect := fun w =>
    (Arm.Isa.run 0 [0xf90017fe,w,0xf94017fe] saved).map (fun y => y.2.r 30)
  let back := fun w =>
    (invoke (inserted a l w) (shifted b) 24 trial initial 6).map (fun t => t.2.1)
  back 0xb9002fe3 == some 0x0000000312345678 &&
  effect 0xb9002fe3 == some 0xabcd000012345678 &&
  back 0xb9002be3 == some 0xabcd000000000003 &&
  effect 0xb9002be3 == some 3

def atCall (a : Image) (b : Sites) :=
  let run := fun img => execute (Walking.code img)
    (Pause.before (Direct.install Handoff.policy (services img b 0 0)) [140])
      2 136 (input 2) initial
  let moved := edit a 34 (a.words[34]?.getD 0+1)
  let tied := (input 5).set 6 3
  (run a).isSome && (run moved).isNone &&
  fee a b tied == some 3 && fee (altered a) b tied == some 3

end Controls
