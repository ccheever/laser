-- @ref LLP 0049.017.011#checking-the-k-caller
import Export
import Application

namespace Settle
open Laser.Portable Laser.Portable.Compose Laser.Portable.Composed
open Sequence Trail
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

def writer (cached : Bool) := if cached then proc_refill else proc_feed
def route (cached : Bool) := if cached then proc_revisit else proc_charge

@[simp] theorem originalParams : proc_feed.params = [.view 0,.edit 1,.scalar 2] := rfl
@[simp] theorem cachedParams : proc_refill.params = proc_feed.params := rfl
@[simp] theorem readerParams : proc_fare.params = [.view 0,.scalar 1] := rfl

-- @ref LLP 0049.017.011#following-the-outer-call
theorem inputs (cached : Bool) {w t v : World} {src ptr xs cap n x y : Nat}
    (first : (writer cached).invoke w [src,word xs,ptr,word cap,word n] = some (t,[x]))
    (second : proc_fare.invoke t [ptr,word cap,word x] = some (v,[y])) :
    (route cached).invoke w [src,xs,ptr,cap,n] = some (v,[x,y]) := by
  have wide : x < 18446744073709551616 := of_decide_eq_true
    (show decide (x < 18446744073709551616) = true from by
      have ok := Compose.Function.result first
      cases cached <;> exact ok)
  have narrow : y < 4294967296 := of_decide_eq_true
    (show decide (y < 4294967296) = true from Compose.Function.result second)
  cases cached <;> simp only [writer,route,Bool.false_eq_true,ite_false,ite_true] at first ⊢
  all_goals
    rw [Compose.Function.invoke]
    simp [proc_charge,proc_revisit,Compose.caller,guard,assign,output,Compose.sequence,call,Compose.bind,Compose.finish,
      compatible,distinct,free,Layout.accepts,fieldsFit,fits,wide,narrow,Argument.words,
      initial,Expr.eval,put,first,second,List.mapM_cons]

def summary (price live : Nat) := longWord (price * 4294967296) ||| live

theorem packedFits (x y : Nat) :
    longWord (y * 4294967296) ||| word x < 18446744073709551616 :=
  Nat.or_lt_two_pow (n:=64) (Nat.mod_lt _ (by decide : 0 < 18446744073709551616))
    (Nat.lt_trans (Nat.mod_lt _ (by decide : 0 < 4294967296)) (by decide))

theorem chooses (cached : Bool) {w v : World} {src ptr xs cap n x y : Nat}
    (flag : Nat) (select : (word flag != 0) = cached)
    (h : (route cached).invoke w [src,word xs,ptr,word cap,word n] = some (v,[x,y])) :
    root.invoke w [src,xs,ptr,cap,n,flag] =
      some (v,[summary y (word x)]) := by
  have d : proc_charge.params = [.view 0,.edit 1,.scalar 2] := rfl
  have e : proc_revisit.params = proc_charge.params := rfl
  apply Compose.Function.invoked rfl
  · exact decide_eq_true (packedFits x y)
  cases cached <;> simp only [route,Bool.false_eq_true,ite_false,ite_true] at h ⊢
  all_goals
    simp at select
    simp [root,proc_settle,Compose.caller,guard,assign,Compose.sequence,call,Compose.bind,
      Compose.branch,Compose.finish,compatible,distinct,free,Argument.words,initial,Expr.eval,Test.eval,
      Cmp.apply,put,h,List.mapM_cons,d,e,checked,checked64,Math.apply,select,summary]

theorem collectEdits (m : Memory) (edits : Writes) (x : Nat) :
    collect m (prependWrites edits (.value x)) = some (applyWrites m edits,edits,x) := by
  induction edits generalizing m with
  | nil => rfl
  | cons pair rest ih =>
    obtain ⟨p,v⟩ := pair
    simp [prependWrites,collect,applyWrites,ih]

def arguments (xs cap n : Nat) := [4096,xs,8192,cap,n]
def initialWorld (m : Memory) (b : Batch) : World :=
  ⟨loadInput m b.input,[12*(b.input.length+1)+3,3*b.live+5],[]⟩

def afterFeed (cached : Bool) (m : Memory) (cap n : Nat) (b : Batch) : World :=
  ⟨applyWrites (loadInput m b.input) b.edits,[3*b.live+5],
    [⟨(writer cached).name,arguments b.input.length cap n,b.edits,pack b.consumed b.live⟩]⟩

def finalWorld (cached : Bool) (m : Memory) (cap n : Nat) (b : Batch) : World :=
  let prior := afterFeed cached m cap n b
  ⟨prior.memory,[],prior.events ++ [⟨proc_fare.name,[8192,cap,b.live],[],b.price⟩]⟩

#print axioms inputs
#print axioms chooses
end Settle
