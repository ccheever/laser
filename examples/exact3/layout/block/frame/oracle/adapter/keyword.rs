fn frame_keyword(display:Display,keyword:SizeKeyword)->bool{
    frame_bridge(35,display as u32,keyword as u32)[0]!=0
}
