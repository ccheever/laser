## For the lead

No shared descriptor change required for call classification. Import
`web_call_check(f: u8) -> u32` or `web_call_can_refuse(f: u8) -> bool`.
Tags 0 through 3 follow CallCheck. Invalid ordinals return 4.
