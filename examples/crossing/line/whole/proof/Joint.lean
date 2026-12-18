-- @ref LLP 0049.019.006#cross-the-slot
import Compose
import Delivery
namespace Line.Edit.Joint
open ArmBlock Laser.Portable
open Search (Input Ready Args)
set_option maxHeartbeats 1800000
set_option maxRecDepth 8192

-- Resolve both roles from the emitted definitions. A bare source
-- companion, or the right words for a different function, cannot do.
def writer := linked "fit"
theorem roles :
    linked? "hit" = some mainEntry ∧ linked? "fit" = some writer ∧
    mainEntry.source = primary ∧ mainEntry.words = Laser.Dispatch.words ∧
    mainEntry.frame = clobbers ∧ writer.source = producer ∧
    writer.apart mainEntry ∧ writer.frame.check writer.words = true := by
  refine ⟨rfl,rfl,rfl,rfl,rfl,rfl,?_,?_⟩ <;> decide +kernel

variable {i : Input} (b : Batch i)
def start (i : Input) (slot : Nat) : Env := ⟨writer.origin,i.env.read,slot⟩

def separate (p bytes q size : Nat) := p+bytes ≤ q ∨ q+size ≤ p

structure Layout (slot : Nat) : Prop where
  search : i.env.origin = mainEntry.origin
  aligned : slot%8 = 0
  extent : slot+8 ≤ 18446744073709551616
  line : separate i.base (4*i.cap) slot 8
  input : separate b.src (4*b.len) slot 8
  output : separate i.env.output 4 slot 8
  readerSlot : separate slot 8 mainEntry.origin mainEntry.bytes
  writerSlot : separate slot 8 writer.origin writer.bytes
  writerLine : separate i.base (4*i.cap) writer.origin writer.bytes
  writerInput : separate b.src (4*b.len) writer.origin writer.bytes
  writerOutput : separate i.env.output 4 writer.origin writer.bytes

def edited (i : Input) (slot : Nat) (w : Writes) :=
  ArmBlock.Edit.replay (start i slot) w

-- Keep the original search origin, result slot, base and capacity.
-- Only the memory, committed prefix and search position change.
def nextInput (slot : Nat) (w : Writes) (x : Nat) (q : Fin 4294967296) : Input :=
  let e := edited i slot w
  { i with env := {i.env with read := (Wide.publish e x).read}
           n := Wide.high e x
           used32 := by rw [Wide.decoded]; exact Nat.mod_lt _ (by decide)
           x := q.val
           pos32 := q.isLt
           a := b.stream
           e := b.ends }

def forwarded (x : Nat) (u : State) := decide (X (u.r 8) = x)

structure Witness (slot : Nat) (s : State) (w : Writes) (x : Nat) : Prop where
  layout : Layout b slot
  args : Start b s.r
  empty : s.result = none
  address : s.r (output producer.params) = slot
  pre : i.ok → Ready i ∧ b.loaded i.env.read
  area : Wide.inside i.base i.cap w = true
  source : execute b s.r 0 = prependWrites w (.value x)
  machine : ∃ pc t, ArmBlock.Edit.Runs writer.words (start i slot) 0 s w pc t ∧
    Wide.End writer.words (edited i slot w) pc t x (fun u => forwarded x u = true)

variable {b} {slot x : Nat} {w : Writes} {s : State}

theorem fresh (h : Witness b slot s w x) (q) (valid : Ready (b.after (execute b s.r) x)) :
    Ready (nextInput b slot w x q) := by
  let j := nextInput b slot w x q
  let old := b.after (execute b s.r) x
  have count : j.n = old.n := Wide.decoded _ _
  refine ⟨⟨valid.ok.1,Nat.le_trans (Nat.le_of_eq count) valid.ok.2⟩,?_,?_,?_⟩
  · exact fun k hk => valid.sorted k (Nat.le_trans hk (Nat.le_of_eq count))
  · change old.e j.n < 4294967296
    rw [count]
    exact valid.fits
  · intro k hk
    have bound := Nat.lt_of_lt_of_le (Nat.lt_of_lt_of_le hk (Nat.le_of_eq count)) valid.ok.2
    change k < i.cap at bound
    have apart := h.layout.line
    unfold separate at apart
    have init := valid.init k (Nat.lt_of_lt_of_le hk (Nat.le_of_eq count))
    change (Wide.publish (edited i slot w) x).read (i.base+4*k) = some (b.ends (k+1))
    rw [Wide.untouched _ _ _ (by change _ < slot ∨ slot+8 ≤ _; omega)]
    simp only [Batch.after,h.source,ArmBlock.Edit.replay_result] at init
    exact init

-- No edit, even a transient store of unchanged data, reaches either
-- text interval. The two output cells preserve both intervals too.
theorem text (h : Witness b slot s w x) (p : Nat)
    (live : (writer.origin ≤ p ∧ p < writer.origin + writer.bytes) ∨
      (mainEntry.origin ≤ p ∧ p < mainEntry.origin + mainEntry.bytes)) :
    (execute b s.r).avoids p ∧
    (Wide.publish (edited i slot w) x).read p = i.env.read p := by
  have a := h.layout.writerLine
  have d := h.layout.writerSlot
  have c := h.layout.readerSlot
  unfold separate at a d c
  have r := b.codeLine
  rw [h.layout.search,show imageBytes = mainEntry.bytes by decide +kernel] at r
  have clean : (execute b s.r).avoids p := by
    rw [h.source]
    exact Wide.outside h.area p (by omega) _
  refine ⟨clean,?_⟩
  rw [Wide.untouched _ _ _ (by change _ < slot ∨ slot+8 ≤ _; omega)]
  have same := Outcome.frame _ i.env.read clean
  rw [h.source,ArmBlock.Edit.replay_result] at same
  exact same

-- An admissible handoff includes the actual register used by the
-- consumer. Reading an old count that happens to give the same rank
-- cannot establish this fact.
def Called (j : Input) (slot : Nat) (s : State) :=
  Args j s ∧ j.env.read (slot+4) = some (W (s.r 2)) ∧
    Agrees (restrict j) s 96 Search.budget j.spec

structure Connected (b : Batch i) (slot : Nat) (s : State) (w : Writes) (x : Nat) : Prop where
  layout : Layout b slot
  args : Start b s.r
  producerRun : Wide.Matches writer.source writer.words writer.frame
    (fun u => forwarded x u = true) (start i slot) s (budget b.len) w x
  intact : ∀ p, ((writer.origin ≤ p ∧ p < writer.origin + writer.bytes) ∨
      (mainEntry.origin ≤ p ∧ p < mainEntry.origin + mainEntry.bytes)) →
    (execute b s.r).avoids p ∧ (Wide.publish (edited i slot w) x).read p = i.env.read p
  searches : ∀ q, let j := nextInput b slot w x q
    j.env.read slot = some (word x) ∧ j.env.read (slot+4) = some j.n ∧
    (if i.ok then ∃ k, Committed b (execute b s.r) x k ∧
        j.n = i.n+k ∧ j.env.read slot = some (b.width k) ∧ Ready j
     else x = 18446744073709551615 ∧ j.n = 4294967295 ∧ j.spec = 4294967295) ∧
    Called j slot (call j) ∧ ∀ t, Args j t → Called j slot t

theorem join (h : Witness b slot s w x) : Connected b slot s w x := by
  obtain ⟨_,_,_,_,_,body,_,frame⟩ := roles
  refine ⟨h.layout,h.args,?_,text h,?_⟩
  · rw [body]
    exact Wide.connect producer writer.words writer.frame (fun u => forwarded x u = true)
      signature.2 h.empty h.address
      (Wide.slot _ h.area h.layout.aligned h.layout.extent h.layout.line)
      frame h.source h.machine
  · intro q
    let j := nextInput b slot w x q
    have count : j.n = (b.after (execute b s.r) x).n := Wide.decoded _ _
    have lo : j.env.read slot = some (word x) := (Wide.cells (edited i slot w) x).1
    have hi : j.env.read (slot+4) = some j.n := by
      rw [count]
      exact (Wide.cells (edited i slot w) x).2
    have consume (v : j.ok → Ready j) (t) (a : Args j t) : Called j slot t :=
      ⟨a,by rw [a.used]; exact hi,Search.agreement a v⟩
    obtain ⟨answer,eq,_,commit,_,_⟩ := compose h.args h.pre 0
    have same : x = answer := by
      rw [h.source,Wide.logAnswer] at eq
      exact Option.some.inj eq
    subst answer
    refine ⟨lo,hi,?_⟩
    by_cases ok : i.ok
    · rw [ite_eq_left ok] at commit ⊢
      obtain ⟨k,c⟩ := commit
      have v := fresh h q c.fresh
      exact ⟨⟨k,c,count.trans c.count,lo.trans (congrArg some c.width),v⟩,
        consume (fun _ => v) _ (setup j),consume (fun _ => v)⟩
    · rw [ite_eq_right ok] at commit ⊢
      have bad : x = 18446744073709551615 := by
        rw [commit.1] at eq
        exact (Option.some.inj eq).symm
      have n : j.n = 4294967295 := by
        rw [count]
        change word (x / 4294967296) = _
        rw [bad]; decide
      have reject : ¬j.ok := by unfold Input.ok; omega
      have v := fun a => False.elim (reject a) (C:=Ready j)
      exact ⟨⟨bad,n,show j.spec = _ by rw [Input.spec,ite_eq_right reject]⟩,
        consume v _ (setup j),consume v⟩

-- A caller can also initialize the consumer's count directly from
-- the return register. This specifies the adapter's state change.
-- It makes no claim about the actual caller's instructions.
def relay (j : Input) (u : State) : State :=
  { u with result := none
           r := fun k => match k with
             | 0 => j.base | 1 => j.cap | 2 => X (u.r 8) / 4294967296
             | 3 => j.x | 4 => j.env.output | _ => u.r k }

theorem forward (h : Connected b slot s w x) :
    ∃ pc t, ArmBlock.Edit.Runs writer.words (start i slot) 0 s w pc t ∧
      Wide.End writer.words (edited i slot w) pc t x (fun u =>
        writer.frame.kept s u ∧ X (u.r 8) = x ∧
        ∀ q, let j := nextInput b slot w x q
             Called j slot (relay j u)) := by
  obtain ⟨_,_,_,_,_,_,_,pc,t,run,clear,d,a,off,k,u,f,addr,val,last,ret,status,res,kept,extra⟩ :=
    h.producerRun
  have reg := of_decide_eq_true extra
  refine ⟨pc,t,run,clear,d,a,off,k,u,f,addr,val,last,ret,status,res,kept,reg,?_⟩
  intro q
  let j := nextInput b slot w x q
  apply (h.searches q).2.2.2.2
  refine ⟨rfl,Nat.mod_eq_of_lt j.cap32,?_,Nat.mod_eq_of_lt j.pos32,rfl,rfl⟩
  change W (X (u.r 8) / 4294967296) = j.n
  rw [reg]
  exact (Wide.decoded _ _).symm

#print axioms join
#print axioms forward
end Line.Edit.Joint
