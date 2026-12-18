fn main() {
    let file_path = "C:\\dev\\rusttester\\test.png";

    let data: Vec<u8> = std::fs::read(file_path).unwrap();
    let mut header: Vec<u8> = Vec::new();
    let mut ihdr: Vec<u8> = Vec::new();

    for i in 0..data.len() {
        print!("{:#x} ", data[i]);
    }

    println!("PNG HEADER (first 8 bytes)");
    for i in 0..8 {
        header.push(data[i]);
        print!(", {:#04X}", data[i]);
    }

    println!(" IHDR:");
    for i in 9..22 {
        ihdr.push(data[i]);
        print!(", {:#04X}", data[i]);
    }

    



}
