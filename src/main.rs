fn main() {
    let w: usize = 20;
    let h: usize = 20;

    let mut buf = vec![0u8; w * h];

    buf = fill_bitmap_randomly(buf);

    let mut out: Vec<u8> = Vec::new();

    //magic bytes
    out.extend_from_slice(b"BENI");

    //add header bytes
    out.extend_from_slice(&(w as u32).to_le_bytes());
    out.extend_from_slice(&(h as u32).to_le_bytes());
    
    // add image bytes
    out.extend_from_slice(&buf);

    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();

    let outfile = format!(".\\out\\out_{}", now);
    
    std::fs::write(outfile, &out).unwrap();

    

}

fn fill_bitmap_randomly(buf: Vec<u8>) -> Vec<u8> {
    let mut buf = buf;

    for i in 0..buf.len() {
        buf[i] = rand::random_range(0..2);
        //print!("{:08b}", buf[i]);
    }

    buf
}
