use std::env;
use std::path::Path;

fn main() {
    let w: usize = 20;
    let h: usize = 20;

    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("-f") => open_file(args.get(2).map(|s| s.as_str())),
        Some("-h") => {
            show_helper_text();
        }
        Some("-help") => show_helper_text(),
        Some("-g") => generate_map(w, h),
        Some("-da") => clear_out_folder(),
        Some(other) => {
            println!("falsches argument: {}{}", other, ", Usage:");
            show_helper_text()
        }
        None => {
            show_helper_text();
        }
    }

    // dbg!(args);
}

fn clear_out_folder() {
    //std::fs::read_dir("C:\\dev\\map\\out\\");
}

fn show_helper_text() {
    println!("Usage: \r\n -f <filename> for opening a file \r\n -g to generate a new file");
}

fn open_file(file_name: Option<&str>) {
    let Some(name) = file_name else {
        println!("Kein Dateiname angegeben");
        return;
    };

    let data: Vec<u8> = std::fs::read(name).unwrap();

    let magic_bytes = b"BENI";

    let mut is_beni_file = true;

    //read magic bytes
    for i in 0..4 {
        if !(data[i] == magic_bytes[i]) {
            is_beni_file = false;
        }
    }

    if is_beni_file == false {
        println!("File is not BENI file");

        return;
    }

    // print!("Data: {:?}", data);

    let mut line_index = 0;

    print!("\n");

    let w = u32::from_le_bytes(data[4..8].try_into().unwrap());
    // let _h = u32::from_le_bytes(data[8..11].try_into().unwrap());

    for i in (12..data.len()).step_by(3) {
        if line_index == w {
            println!("");
            // print!("\n {}", line_index);
            line_index = 0;
        }

        let r = data[i] as u32;
        let g = data[i + 1] as u32;
        let b = data[i + 2] as u32;

        line_index = line_index + 1;
        print!("\x1b[38;2;{};{};{}m██\x1b[0m", r, g, b);
        // print!("{}", data[i]);
    }

    print!("\n");
}

fn generate_map(w: usize, h: usize) {
    let mut buf = vec![0u8; (w * h) * 3];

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

    let outfile = Path::new("out").join(format!("{}.bni", now));

    println!("wrote output file to {:?}", outfile);

    std::fs::write(outfile, &out).unwrap();
}

fn fill_bitmap_randomly(buf: Vec<u8>) -> Vec<u8> {
    let mut buf = buf;

    for i in 0..buf.len() {
        buf[i] = rand::random_range(0..255);
        //print!("{:08b}", buf[i]);
    }

    buf
}
