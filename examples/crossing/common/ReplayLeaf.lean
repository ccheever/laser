-- @ref LLP 0049.017.014#executing-the-provider
import ByteLeaf

namespace ByteLeaf
open Route
open Journal (Memory)

-- The only conversion used to install a body in a caller. Each
-- recorded word edit appears once, in execution order.
def edits : Log → List Journal.Write
  | [] => []
  | .read .. :: l => edits l
  | .write a w :: l => edits l ++ [⟨a,w,false⟩]

def applyEdits (m : Memory) (l : Log) :=
  (edits l).foldl (fun mem w => w.apply mem) m

-- Expose the terminal memory without changing the execution hooks.
def terminal : Policy (Log × Memory) (ReturnState × Memory) where
  fetch := policy.fetch
  call := policy.call
  load8 := policy.load8
  store := policy.store
  done s l link := some (⟨s.r,link,l.1⟩,l.2)

def replaying (m : Memory) : Policy Log ReturnState where
  fetch := extended
  call _ _ _ _ := none
  load8 a l :=
    let b := ByteView.read (applyEdits m l) a
    some (b,.read a b::l)
  store a v l := some (.write a v::l)
  done s l link := some ⟨s.r,link,l⟩

def attach (m : Memory) (l : Log) := (l,applyEdits m l)
def output (m : Memory) (y : ReturnState) := (y,applyEdits m y.log)

theorem records (m : Memory) :
    Transport (replaying m) terminal (attach m) (output m) := by
  refine ⟨rfl,rfl,fun _ => rfl,fun _ _ _ => rfl,fun _ _ _ => rfl,fun _ _ _ _ => rfl,
    fun _ _ => rfl,fun _ _ => rfl,fun _ _ => rfl,?_,fun _ _ _ => rfl,fun _ _ _ => rfl⟩
  intro a v l
  simp only [terminal,policy,replaying,attach,applyEdits,edits,List.foldl_append,
    List.foldl_cons,List.foldl_nil,Option.map_some,Journal.Write.apply]
  rfl

theorem forget : Transport terminal policy id Prod.fst :=
  ⟨rfl,rfl,fun _ => rfl,fun _ _ _ => rfl,fun _ _ _ => rfl,fun _ _ _ _ => rfl,
    fun _ _ => rfl,fun _ _ => rfl,fun _ _ => rfl,fun _ _ _ => rfl,fun _ _ _ => rfl,
    fun _ _ _ => rfl⟩

-- The input log is empty. Graph, PC, fuel, initial registers and
-- initial memory are arbitrary. Repeated or interleaved edits work.
theorem correspondence (code : Code) (n : Nat) (pc : Int) (s : State) (m : Memory) :
    execute code terminal n pc s ([],m) =
      (execute code policy n pc s ([],m)).map (output m) := by
  have a := (records m).run code n pc s []
  change execute code terminal n pc s ([],m) = _ at a
  have b := forget.run code n pc s ([],m)
  change execute code policy n pc s ([],m) = _ at b
  rw [b,a]
  cases execute code (replaying m) n pc s [] <;> rfl

theorem returned {p : Text} {m n s y} (h : p.run m 0 n s [] = some y) :
    execute p.code terminal n p.pc s ([],m) = some (y,applyEdits m y.log) := by
  rw [correspondence]
  change execute p.code policy n p.pc s ([],m) = some y at h
  rw [h];rfl
end ByteLeaf
