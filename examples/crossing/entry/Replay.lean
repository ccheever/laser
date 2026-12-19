-- @ref LLP 0049.019.007#revised-experiment
import Inputs
namespace ArmBlock.Inputs
open Laser.Portable
set_option maxHeartbeats 1500000

def reads (m : Mask) : Op → Bool
  | .act a => needs m a
  | .branch .. => m.f
  | .zero i _ | .nonzero i _ => m.w i
  | .indirect i => m.r i
  | .loadByte .. => false
  | .jump _ | .ret => true
  | .pairStore d b a o => m.v d && m.v b && m.r a && m.offset o
  | .pairStoreW d b a o => m.r d && m.r b && m.r a && m.offset o
  | .storePost d a o | .output64 d a o => m.r d && m.r a && m.offset o

def written (m : Mask) : Op → Mask
  | .act a => after m a
  | _ => m

variable {m : Mask} {s t u : State} {e : Env} {ws : Words} {pc k : Nat} {op : Op} {w : Writes}

theorem Same.advance (h : Same m s t) (ok : reads m op = true)
    (step : next e pc s op = some (k,u)) :
    ∃ v, next e pc t op = some (k,v) ∧ Same (written m op) u v := by
  cases op <;> simp only [reads] at ok
  case act =>
    simp only [next,Option.map_eq_some_iff,Prod.mk.injEq] at step
    obtain ⟨_,a,rfl,rfl⟩ := step
    obtain ⟨v,eq,b⟩ := h.action ok a
    exact ⟨v,by rw [next,eq]; rfl,b⟩
  case ret | loadByte | pairStore | pairStoreW | storePost | output64 => contradiction
  case indirect =>
    simp only [next,h.r _ ok,Option.bind_eq_bind,Option.bind_eq_some_iff,Option.pure_def,
      Option.some.injEq,Prod.mk.injEq] at step ⊢
    obtain ⟨j,guard,eq,rfl⟩ := step
    exact ⟨t,⟨j,guard,eq,rfl⟩,h⟩
  all_goals
    simp_all only [next,State.low,h.w,h.f,Option.some.injEq,Prod.mk.injEq]
    obtain ⟨rfl,rfl⟩ := step
    exact ⟨t,by simp,h⟩

theorem Same.follow (h : Same m s t) (code : fetch ws pc = some op)
    (ok : reads m op = true) (step : Path.step e pc s (Trace.target e k u w) op) :
    ∃ v, Edit.Runs ws e pc t w k v ∧ Same (written m op) u v := by
  have plain (a : Op) (f : fetch ws pc = some a) (guard : reads m a = true)
      (run : Path.ordinary e pc s (Trace.target e k u w) a) :
      ∃ v, Edit.Runs ws e pc t w k v ∧ Same (written m a) u v := by
    unfold Path.ordinary at run
    split at run
    · contradiction
    · rename_i j y ex
      obtain ⟨rfl,rfl,rfl,_⟩ := run
      obtain ⟨v,n,b⟩ := h.advance guard ex
      exact ⟨v,.plain f n .same,b⟩
  cases op
  case pairStore d b a o | pairStoreW d b a o =>
    obtain ⟨empty,align,bound,rfl,rfl,rfl,_⟩ := step
    simp only [reads,Bool.and_eq_true] at ok
    obtain ⟨⟨⟨x,y⟩,z⟩,off⟩ := ok
    have addr := (congrArg (o.get t) (h.r _ z)).trans (h.offset o _ off)
    first
    | rw [← h.v _ x,← h.v _ y]
      exact ⟨t,.store code (h.result.trans empty) addr align bound .same,h⟩
    | rw [← h.r _ x,← h.r _ y]
      exact ⟨t,.storeW code (h.result.trans empty) addr align bound .same,h⟩
  case storePost d a o =>
    obtain ⟨empty,align,bound,rfl,rfl,rfl,_⟩ := step
    simp only [reads,Bool.and_eq_true] at ok
    obtain ⟨⟨x,y⟩,off⟩ := ok
    have low : t.low d = s.low d := by simp [State.low,h.r d x]
    rw [← h.r a y] at align bound
    rw [← low,← h.r a y]
    refine ⟨_,.storePost code (h.result.trans empty) align bound .same,?_⟩
    rw [h.offset o _ off]
    exact ⟨fun j b => (h.set a _).r j (by exact Bool.or_eq_true _ _ |>.mpr (.inr b)),
      fun j b => (h.set a _).w j (by exact Bool.or_eq_true _ _ |>.mpr (.inr b)),h.v,h.f,h.result⟩
  -- @ref LLP 0049.017.010.003#share-the-edit-step-with-concrete-replay
  case act action =>
    cases action <;> try exact plain _ code ok step
    case store d a o =>
      by_cases eq : o.get s (s.r a) = e.output
      · apply plain _ code ok
        simpa only [Path.step,Path.change,ite_eq_left eq] using step
      · simp only [Path.step,Path.change,ite_eq_right eq] at step
        obtain ⟨empty,align,bound,rfl,rfl,rfl,_⟩ := step
        simp only [reads,needs,Bool.and_eq_true] at ok
        obtain ⟨⟨data,base⟩,off⟩ := ok
        have addr := (congrArg (o.get t) (h.r _ base)).trans (h.offset o _ off)
        have low : t.low d = s.low d := by simp [State.low,h.w d data]
        rw [← low]
        exact ⟨t,.storeAt code (h.result.trans empty) addr eq align bound .same,h⟩
  all_goals exact plain _ code ok step

-- Check on the concrete state. Transport the entire ordered log,
-- including data-dependent control, to every agreeing entry state.
def replay (ws : Words) (stop : Trace.Cut) (post : Mask → Trace.Test) :
    Nat → Mask → Trace.Test
  | 0, _, _, _, _, _ => false
  | n+1, m, e, pc, s, acc =>
    match fetch ws pc with
    | none => false
    | some a => reads m a &&
      if stop pc a then post m e pc s acc
      else Trace.step e pc s (fun mem j r v => replay ws stop post n (written m a)
        mem j r (acc++v)) a

theorem lift {stop post n acc} (h : Same m s t)
    (ok : replay ws stop post n m e pc s acc = true) :
    ∃ k u w v known, Edit.Runs ws e pc t w k v ∧ Same known u v ∧
      post known (Edit.replay e w) k u (acc++w) = true := by
  induction n generalizing m e pc s t acc with
  | zero => contradiction
  | succ n ih =>
    rw [replay] at ok
    cases code : fetch ws pc with
    | none => rw [code] at ok; contradiction
    | some a =>
      rw [code] at ok
      obtain ⟨guard,done⟩ := (Bool.and_eq_true _ _).mp ok
      split at done
      · exact ⟨pc,s,[],t,m,.same,h,by rw [List.append_nil]; exact done⟩
      · obtain ⟨j,y,z,step,go⟩ := Trace.pin (Trace.implies done)
        obtain ⟨r,one,b⟩ := h.follow code guard step
        obtain ⟨k,u,w,v,known,rest,p,last⟩ := ih b go
        exact ⟨k,u,z++w,v,known,one.thenRun rest,p,
          by rw [Edit.replay_append,← List.append_assoc]; exact last⟩
end ArmBlock.Inputs

namespace ArmBlock.Inputs
open Laser.Portable

-- @ref LLP 0049.017.010.003#share-the-edit-step-with-concrete-replay
-- A complete wide publication must reserve both words, even if
-- the edit and the final store would write identical values.
def reserves (e : Env) (log : Writes) :=
  decide (e.output%8 = 0 ∧ e.output+8 ≤ 18446744073709551616) &&
  log.all (fun p => decide (p.1+4 ≤ e.output ∨ e.output+8 ≤ p.1))

theorem reserves_iff {e log} : reserves e log = true ↔ Edit.SlotFor 8 e log := by
  simp [reserves,Edit.SlotFor,List.all_eq_true,and_assoc]

-- A wide result may be requested again in a specific full register
-- at RET. Require it to be known even after the epilogue.
def check (ws : Words) (m : Mask) (x reg : Nat) (log : Writes) (e : Env) (s : State) : Bool :=
  let exit := fun (k : Mask) (env : Env) pc t w =>
    k.r 0 && k.r reg && Wide.returned ws x env pc t w && decide (X (t.r reg) = x)
  let publish : Mask → Trace.Test := fun k env pc t w =>
    match fetch ws pc with
    | some (.output64 d a off) =>
      reads k (.output64 d a off) &&
      decide (w = log ∧ t.result = none ∧ off.get t (t.r a) = env.output ∧ X (t.r d) = x) &&
      replay ws Wide.exit exit (ws.length+1) k (Wide.publish env x) (pc+1)
        {t with result := some x} []
    | _ => false
  reserves e log &&
  replay ws Wide.publication publish (4*ws.length+1) m e 0 s []

theorem resultSlot {ws m s x reg log e} (ok : check ws m x reg log e s = true) :
    Edit.SlotFor 8 e log :=
  reserves_iff.mp ((Bool.and_eq_true _ _).mp ok).1

theorem execute {ws m s t x reg log e} (h : Same m s t) (ok : check ws m x reg log e s = true) :
    ∃ pc v, Edit.Runs ws e 0 t log pc v ∧ Wide.End ws (Edit.replay e log) pc v x
      (fun y => decide (X (y.r reg) = x) = true) := by
  unfold check at ok
  obtain ⟨_,ok⟩ := (Bool.and_eq_true _ _).mp ok
  obtain ⟨pc,u,w,v,k,run,agree,done⟩ := lift h ok
  split at done
  · rename_i d a off code
    simp only [Bool.and_eq_true,reads,decide_eq_true_eq,List.nil_append] at done
    obtain ⟨⟨⟨⟨data,base⟩,offset⟩,rfl,empty,addr,val⟩,tail⟩ := done
    have pub : Same k {u with result := some x} {v with result := some x} :=
      ⟨agree.r,agree.w,agree.v,agree.f,rfl⟩
    obtain ⟨j,p,z,y,out,steps,last,back⟩ := lift pub tail
    simp only [Bool.and_eq_true,Wide.returned,List.nil_append,decide_eq_true_eq] at back
    obtain ⟨⟨⟨zero,known⟩,rfl,ret,status,res⟩,extra⟩ := back
    exact ⟨pc,v,run,agree.result.trans empty,d,a,off,j,y,code,
      by rw [agree.r _ base,agree.offset _ _ offset,addr],
      by rw [agree.r _ data,val],steps,ret,(last.r 0 zero).trans status,last.result.trans res,
      by simp [last.r reg known,extra]⟩
  · contradiction
#print axioms execute
end ArmBlock.Inputs
