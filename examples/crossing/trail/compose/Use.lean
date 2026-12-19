-- @ref LLP 0049.017.011#checking-the-k-caller
import SourceCall
import Sample

namespace Settle
open Laser.Portable Laser.Portable.Compose Laser.Portable.Composed ArmBlock Sequence Trail
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

def receipt : Layout :=
  .record (spelling "Receipt") 16 8
    [⟨spelling "packet",0,8⟩,⟨spelling "price",8,4⟩]

-- Check the declarations behind the names, including the fields
-- and their byte offsets.
def matchesProvider (cached : Bool) (p : Provider) :=
  root.name = spelling "settle" ∧ root.exported = true ∧ root.layout = .scalar 8 ∧
  root.params = [.view 0,.edit 1,.scalar 2,.scalar 3] ∧
  (route cached).params = [.view 0,.edit 1,.scalar 2] ∧
  (route cached).layout = receipt ∧ (route cached).exported = true ∧
  p.binding.caller.symbol = spelling "_elm_" ++ (route cached).name ∧
  p.binding.writer.symbol = spelling "_elm_" ++ (writer cached).name ∧
  p.binding.reader.symbol = spelling "_elm_" ++ proc_fare.name ∧
  p.binding.writer.source = (if cached then source_refill else source_feed) ∧
  p.binding.reader.source = source_fare

def agrees (flag cap n : Nat) (m : Memory) (b : Batch) (u : Link.Cpu) :=
  let cached := word flag != 0
  let first := initialWorld m b
  let last := finalWorld cached m cap n b
  (route cached).invoke first (arguments b.input.length cap n) =
    some (last,[pack b.consumed b.live,b.price]) ∧
  root.invoke first [4096,b.input.length,8192,cap,n,flag] =
    some (last,[summary b.price b.live]) ∧
  u.mem 12288 = some b.live ∧ u.mem 12292 = some b.consumed ∧ u.mem 12296 = some b.price ∧
  ∀ p, p ≠ 12288 → p ≠ 12292 → p ≠ 12296 → u.mem p = last.memory p

-- Normal source calls thread the edited memory. Only the machine side
-- publishes to the three result cells. Every other address must agree.
theorem settle (flag : Nat) (p : Provider) {m cap n} (xs : List Nat)
    (capacity : cap ≤ 1024) (own : owns m cap n) (size : xs.length ≤ 1024) :
    ∃ b u, b.input = xs ∧ linked p m cap n b u ∧ agrees flag cap n m b u := by
  obtain ⟨b,u,input,exec,ok⟩ := Sequence.step p xs own capacity size
  have eq := raw (word flag != 0) p capacity own exec ok
  have length : word b.input.length = b.input.length := Nat.mod_eq_of_lt (by rw [input]; omega)
  have width : word cap = cap := Nat.mod_eq_of_lt (by omega)
  have limit := own.2.2.2.1
  have used : word n = n := Nat.mod_eq_of_lt (by omega)
  have small := exec.2.2.2.2.2.2.2.2.1
  have low : word (pack b.consumed b.live) = b.live := by unfold word pack; omega
  refine ⟨b,u,input,exec,eq,?_,exec.2.2.2.2.2.2.1,exec.2.2.2.1,exec.2.2.2.2.1,?_⟩
  · have charge : (route (word flag != 0)).invoke (initialWorld m b)
        [4096,word b.input.length,8192,word cap,word n] =
        some (finalWorld (word flag != 0) m cap n b,[pack b.consumed b.live,b.price]) := by
      rw [length,width,used]; exact eq
    have run := chooses _ flag rfl charge
    rw [low] at run
    exact run
  · intro ptr lo hi price
    rw [exec.2.2.1]
    simp [Sequence.finish,Sequence.published,finalWorld,afterFeed,Wide.publish,Edit.replay,Edit.pairW,
      applyWrites,update,lo,hi,price]

-- Even on the rejected call, check both K bodies, their result and the
-- absence of edits to a memory that initially contains no readable word.
def bad (flag : Nat) :=
  let cached := word flag != 0
  let m : Memory := fun _ => none
  let w : World := ⟨m,[2,2],[]⟩
  let v : World := ⟨m,[],[⟨(writer cached).name,arguments 0 3 4,[],18446744073709551615⟩,
    ⟨proc_fare.name,[8192,3,4294967295],[],4294967295⟩]⟩
  (route cached).invoke w (arguments 0 3 4) = some (v,[18446744073709551615,4294967295]) ∧
  root.invoke w [4096,0,8192,3,4,flag] = some (v,[18446744073709551615])

theorem badInputs (flag : Nat) : bad flag := by
  unfold bad
  dsimp only
  have first : (route (word flag != 0)).invoke ⟨fun _ => none,[2,2],[]⟩ (arguments 0 3 4) =
      some (⟨fun _ => none,[],[⟨(writer (word flag != 0)).name,arguments 0 3 4,[],18446744073709551615⟩,
        ⟨proc_fare.name,[8192,3,4294967295],[],4294967295⟩]⟩,[18446744073709551615,4294967295]) := by
    cases (word flag != 0) <;> rfl
  exact ⟨first,chooses _ (xs:=0) (cap:=3) (n:=4) (x:=18446744073709551615) (y:=4294967295) flag rfl first⟩

#print axioms settle
#print axioms badInputs
end Settle
