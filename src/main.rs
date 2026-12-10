use std::env;

fn main() {

    let w: usize = 250;
    let h: usize = 250;

    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("-f") => open_file(args.get(2).map(|s| s.as_str())),
        Some("-h") => { show_helper_text(); }
        Some("-help") => { show_helper_text() }
        Some("-g") => { generate_map(w, h) }
        Some("-da") => { clear_out_folder() }
        Some(other) => { println!("falsches argument: {}{}", other, ", Usage:"); show_helper_text()}
        None => { generate_map(w, h); }
    }

    dbg!(args);

  

    generate_map(w, h);
}

fn clear_out_folder() {
    std::fs::read_dir("C:\\dev\\map\\out\\");
}

fn show_helper_text(){
    println!("Usage: \r\n -f <filename> for opening a file \r\n -g to generate a new file");
}

fn open_file(file_name: Option<&str>) {}

fn generate_map(w: usize, h: usize) {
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

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let outfile = format!("C:\\dev\\map\\out\\out_{}", now);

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
