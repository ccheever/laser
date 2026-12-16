fn main() {
    // write
    {
        let buf=storage(8);
        assert!(attempt(||adapter::write(&buf,7,&[1])).is_none(),"stock result: write");
    }
    // read
    {
        let buf=storage(8);
        assert_eq!(adapter::read(&buf,3,4,2).unwrap(),[3,20,71,88],"stock result: read");
    }
    // read_bytes
    {
        let buf=storage(8);
        assert!(attempt(||adapter::read_bytes(&buf,8)).is_none(),"stock result: read_bytes");
    }
    // private_buffer
    {
        let d=Device{limit:8,succeed:true,asked:Cell::new(None)};
        assert!(adapter::private_buffer(&d,8).is_err(),"stock result: private_buffer");
    }
    // compute_set_bytes
    {
        let enc=Encoder(Cell::new(0));
        assert!(attempt(||adapter::compute_set_bytes(&enc,3,&[0u8;4096])).is_none(),"stock result: compute_set_bytes");
    }
}
