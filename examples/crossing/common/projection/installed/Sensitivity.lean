-- @ref LLP 0049.017.014#chunk-contracts
import Images

namespace Sensitivity
open O2.ISA ReaderISA
set_option maxRecDepth 12000
set_option maxHeartbeats 2200000

-- Repeat the successful indexed load, adjusting all three distances.
-- The second load has identical permissions and returns the same bits.
def twice : IndexRead.Code :=
  let a := IndexRead.indexed
  let body := a.words.zipIdx.map fun (w,i) => if i ∈ [0,2,4] then w+32 else w
  {a with words := body.take 6 ++ body.drop 5, fuel := fun _ => 11}

theorem readAgain {w : List I} (f : Indexed w 5) (g : Indexed w 6) :
    Fetch w 5 7 false := by
  intro s h
  have firstLoad := indexed f s h
  have again := indexed g (s.set 8 (ReaderISA.read s)) h
  have same : ((s.set 8 (ReaderISA.read s)).set 8 (ReaderISA.read s)) = s.set 8 (ReaderISA.read s) := by
    simp only [K.set,Arm64.RegFile.write]
    congr 2
    funext i
    split <;> rfl
  change Leg w 6 _ _ ((s.set 8 (ReaderISA.read s)).set 8 (ReaderISA.read s)) at again
  rw [same] at again
  exact firstLoad.next again

-- This is a positive proof of the difference in what the contracts ask.
theorem distinction :
    Executes (words twice) false ∧ ¬IndexRead.Implements twice := by
  refine ⟨?_,IndexRead.refused _ (IndexRead.sample 9 9 1) rfl⟩
  refine forked (i := 7) (j := 10) ?_ (readAgain ?_ ?_) ?_ ?_ ?_
  all_goals first
    | exact ⟨by decide,rfl,by intro h; cases h⟩
    | constructor <;> exact ⟨by decide,rfl,by intro h; cases h⟩

theorem noTruncation : ¬Checked {IndexRead.indexed with words := [2^32]} := by
  intro h
  exact (Nat.lt_irrefl _) (h.fits (2^32) (by simp))

#print axioms distinction
#print axioms noTruncation

open Images
def name := uv (Sample.seed+1)
def fault (s : CPU) := s.status == .Exception "permission fault"

-- All edited bodies run only inside the external semantics.
def xorWord (a : IndexRead.Code) (i mask : Nat) :=
  {a with words := a.words.set i (a.words[i]!.xor mask)}

def x19 :=
  let a := IndexRead.unfolded
  {a with words := (a.words.set 5 (a.words[5]! + 10)).set 6 (a.words[6]! + 320)}

-- Add a completely discarded load on the rejection path as well.
def discarded : IndexRead.Code :=
  let a := IndexRead.indexed
  {a with words := a.words[5]! :: a.words, fuel := fun _ => 11}

#guard returned (run twice name true) 0x81000001
#guard returned (run discarded 1 true) miss
#guard fault (run discarded 1 false)
#guard fault (run (xorWord IndexRead.unfolded 6 1024) name true)
#guard fault (run (edit 4 10) name true 2)
#guard returned (run (edit 0 (2^24)) name true) miss
#guard (run x19 name true).regs.read 19 == uv (Sample.dataBase+4)
#guard returned (run (edit 9 32) 1 false) 0
#guard (run (edit 7 32) name true).regs.read 0 == 1
#guard (run (edit 8 96) name true).pc == 91
#guard returned (run (xorWord IndexRead.portable 3 32) 1 false) 0

def shiftedSP : IndexRead.Code :=
  let a := IndexRead.indexed
  {a with words := 0xd10043ff :: a.words, fuel := fun _ => 11}

#guard returned (run shiftedSP name true) 0x81000001 &&
  (run shiftedSP name true).sp == 4080

def start : K :=
  Sample.call IndexRead.indexed ⟨#[4,3,2,1,1,0,0,129]⟩ true name 1

def execute (s : K) := walk (s.place default (uv IndexRead.indexed.base)) 16

def withoutByte (p : U) : K :=
  {start with mem := ⟨fun i => if i = p then none else start.mem.cells i⟩}

#guard fault (execute (withoutByte (uv (Sample.dataBase+7))))
#guard fault (execute (withoutByte (uv (Sample.replyBase+7))))
#guard fault (execute (start.set 5 (uv IndexRead.indexed.base)))
#guard fault (execute (start.set 5 (uv Sample.dataBase)))
def interrupted := execute (withoutByte (uv (IndexRead.indexed.base+31)))

#guard interrupted.pc == uv (IndexRead.indexed.base+28) &&
  (Arm64.CpuProgram.fetchMem ({} : Program) interrupted.mem interrupted.pc).isNone

-- A permitted but aliased reply still overwrites data. Separation
-- belongs in the caller contract, regardless of the branch taken.
def overlap : K :=
  { (start.set 5 (uv Sample.dataBase)).set 3 1 with mem :=
    ⟨fun p => if Sample.dataBase ≤ p.toNat ∧ p.toNat < Sample.dataBase+8 then
      some (some (.rw,()),start.mem.read8 p) else start.mem.cells p⟩ }

#guard (execute overlap).status == .Running && (execute overlap).pc == 65536 &&
  overlap.mem.read64 (uv Sample.dataBase) != miss &&
  (execute overlap).mem.read64 (uv Sample.dataBase) == miss

end Sensitivity
