-- @ref LLP 0049.017.014#chunk-contracts
import LayoutISA
import Readers

namespace Images
open ReaderISA O2.ISA
set_option maxRecDepth 12000
set_option maxHeartbeats 2000000

-- Decode by kernel reduction. All displacements and register roles
-- must match the extracted words. Nothing here supplies machine axioms.
local macro "word" : tactic =>
  `(tactic| exact ⟨by decide,rfl,by intro h; cases h⟩)

theorem scaled : Checked IndexRead.indexed := by
  refine ⟨by decide,?_,IndexRead.summary (IndexRead.run IndexRead.direct)⟩
  refine forked (i := 6) (j := 9) ?_ (direct ?_) ?_ ?_ ?_
  all_goals first | word | constructor <;> word

theorem separate : Checked IndexRead.unfolded := by
  refine ⟨by decide,?_,IndexRead.summary (IndexRead.run IndexRead.expanded)⟩
  refine forked (i := 7) (j := 10) ?_ (expanded ?_) ?_ ?_ ?_
  all_goals first | word | constructor <;> word

theorem generated : Checked IndexRead.portable := by
  refine ⟨by decide,?_,IndexRead.summary IndexRead.compiled⟩
  refine shared (i := 7) ?_ ?_ (direct ?_) ?_
  all_goals first | word | constructor <;> word

#print axioms scaled
#print axioms separate
#print axioms generated


-- Check that the antecedents hold at the actual addresses. Combine this
-- with each universal execution proof, including the absent-payload case.
def Works (a : IndexRead.Code) :=
  (∀ (snap : LaserP.Settlement.Snapshot), Sample.Shape (Receipt.joined snap.pair) →
    ∀ (want : U) (index : I),
      let d := Receipt.joined snap.pair
      let s := Sample.call a d true want index
      Loaded (words a) s.mem (uv a.base) ∧ Joint a s Sample.dataBase d) ∧
    (∀ (data : ByteArray) (index : I),
      let s := Sample.call a data false (uv Sample.seed) index
      Loaded (words a) s.mem (uv a.base) ∧
        (∀ p : U, Sample.dataBase ≤ p.toNat → s.mem.cells p = none) ∧ Installed a s miss)

theorem works {a} (h : Checked a) (fit : Sample.site a) : Works a :=
  ⟨fun _ admit => Sample.exampleRead h fit admit,fun _ => Sample.absent h fit⟩

theorem allImages :
    Works IndexRead.indexed ∧ Works IndexRead.unfolded ∧ Works IndexRead.portable :=
  ⟨works scaled (by decide),works separate (by decide),works generated (by decide)⟩

-- Exercise the external fetcher in memory with and without the payload.
-- The fuel here is only a test limit. No bound occurs in Installed.
def walk (s : CPU) : Nat → CPU
  | 0 => s
  | n+1 =>
    if s.pc = 65536 ∨ s.status ≠ .Running then s else
    match Arm64.CpuProgram.fetchMem ({} : Program) s.mem s.pc with
    | none => s
    | some op => walk (Arm64.execInstPure op s) n

def run (a : IndexRead.Code) (want : U) (present : Bool) (index : I := 1) : CPU :=
  let data : ByteArray := ⟨#[4,3,2,1,1,0,0,129]⟩
  let s := Sample.call a data present want index
  walk (s.place default (uv a.base)) 16

def returned (s : CPU) (v : U) : Bool :=
  s.pc == 65536 && s.status == .Running && s.regs.read 0 == 0 &&
    s.regs.read 19 == 91 && s.mem.read64 (uv Sample.replyBase) == v

def controls (a : IndexRead.Code) :=
  let name := uv (Sample.seed+1)
  returned (run a name true) 0x81000001 && returned (run a 1 false) miss &&
  returned (run a name false 2) miss && (run a name false).status == .Exception "permission fault"

def edit (i n : Nat) : IndexRead.Code :=
  let a := IndexRead.indexed
  {a with words := a.words.set i (a.words[i]!.xor n)}

#guard controls IndexRead.indexed
#guard controls IndexRead.unfolded
#guard controls IndexRead.portable
#guard (run (edit 1 (2^31)) 1 false).status == .Exception "permission fault"
#guard returned (run (edit 1 (2^31)) 1 true) 0x81000001
#guard returned (run (edit 6 10) (uv (Sample.seed+1)) true) (uv (Sample.seed+1))

#print axioms allImages
#print axioms ReaderISA.retain
#print axioms ReaderISA.refused
#print axioms ReaderISA.physical
#print axioms ReaderISA.installed
#print axioms ReaderISA.Sample.absent
#print axioms ReaderISA.Sample.exampleRead
end Images
