// io_and_files.rs
// I/O and files: std::fs, std::io, BufReader/Writer.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};

fn main() {
    // Write a file.
    let mut f = File::create("/tmp/scratchpad/out.txt").unwrap();
    f.write_all(b"hello\nworld\n").unwrap();

    // Read whole file.
    let content = fs::read_to_string("/tmp/scratchpad/out.txt").unwrap();
    println!("content:\n{}", content);

    // Buffered read line by line.
    let file = File::open("/tmp/scratchpad/out.txt").unwrap();
    let reader = BufReader::new(file);
    for line in reader.lines() {
        println!("line: {}", line.unwrap());
    }

    // Buffered writer.
    let file = File::create("/tmp/scratchpad/out2.txt").unwrap();
    let mut w = BufWriter::new(file);
    writeln!(w, "buffered line").unwrap();
    w.flush().unwrap();

    // stdin / stdout.
    // let mut input = String::new();
    // io::stdin().read_line(&mut input).unwrap();
    let _ = io::stdout().write_all(b"stdout write\n").unwrap();
}
