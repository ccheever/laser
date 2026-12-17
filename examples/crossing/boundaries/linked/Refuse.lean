-- Exercise the symbolic checker directly, independently of the file comparison.
-- None of the modified words are executed as instructions.
namespace Laser.Machine.Caller.Fold
open Image

private def accepts (c : Code) : Bool :=
  match establish c with
  | none => false
  | some h => (List.range c.width).all (finish c h)

private def replaceWord (c : Code) (a b : Nat) : Code :=
  { c with words := c.words.map (fun w => if w == a then b else w) }

private def refused (c : Code) (a b : Nat) : Bool :=
  c.words.contains a && !accepts (replaceWord c a b)

#guard accepts image

private def exercises (c : Code) : Bool :=
  if !c.testZero then
    refused c 0xaa0103eb 0xaa0003eb && -- saved row
    refused c 0xaa0103e9 0xaa0003e9    -- saved length
  else if c.width == 8 then
    refused c 0xd1038120 0xd1030120    -- negative bias
  else
    let interior := replaceWord (replaceWord c 0x6b01015f 0x7100815f) 0x540000a8 0x54000080
    let collapsed := [0x9a8d15ad,0x9a8e15ce,0x9a8f15ef].foldl
      (fun t w => replaceWord t w 0x9a8c158c) c
    c.width == 4 && c.split &&
    c.words.contains 0x6b01015f && c.words.contains 0x540000a8 &&
    !accepts interior && -- equality only at an interior cursor
    !accepts collapsed && accepts {collapsed with split := false} &&
    refused c 0x91008120 0x91000120 && -- repeated row
    refused c 0x71003d7f 0x7100017f && -- take another group with a short tail
    refused c 0x8b2a4d00 0x8b2acd00 && -- signed index
    refused c 0x8b2a4d00 0x8b2a4900 && -- wrong scale
    refused c 0x9a8e15ce 0x9a8e05ce && -- delayed condition inverted
    refused c 0x8b0b0129 0x8b090129 && -- drop and duplicate a partial
    refused c 0x52800080 0x52800060 && -- wrong error
    refused c 0xd2800001 0xd2800021 && -- error payload
    refused c 0xaa0903e1 0xaa0a03e1 && -- wrong return
    refused c 0x91020129 0x91010129 && -- wrong back step
    refused c 0x54000080 0x54000081 && -- invert entry condition
    refused c 0x1100414a 0x1100214a && -- wrong cursor
    refused c 0xd280000c 0xd2800013    -- unsaved callee register

#guard exercises image
end Laser.Machine.Caller.Fold
