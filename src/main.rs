fn main() {
    let w: usize = 4;
    let h: usize = 3;

    let mut buf = vec![0u8; w * h];

    println!("{}", buf.len());

    buf = fill_bitmap_randomly(buf);

    //create header
    let bytes: [u8; 4] = 1920u32.to_le_bytes();

    let mut out: Vec<u8> = Vec::new();

    out.extend_from_slice(&bytes);
    out.extend_from_slice(&buf);

    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();

    let outfile = format!(".\\out\\out_{}.beni", now);
    
    std::fs::write(outfile, &out).unwrap();

}

fn fill_bitmap_randomly(buf: Vec<u8>) -> Vec<u8> {
    let mut buf = buf;

    for i in 0..buf.len() {
        buf[i] = rand::random_range(0..2);
        print!("{:08b}", buf[i]);
    }

    buf
}
