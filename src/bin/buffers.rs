use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let f: File = File::open("test.txt")?;

    let reader: BufReader<File> = BufReader::new(f);
    // let mut reader: BufReader<File> = BufReader::new(f);

    // let mut line: String = String::new();
    // reader.read_line(&mut line)?;
    // let mut line: String = String::new();
    // let len: usize = reader.read_line(&mut line)?;

    // println!("Line is {len} bytes long");
    // println!("{line}");

    // for l in reader.lines() {
    //     println!("{}", l.unwrap());
    // }

    let res = reader.lines().map(|l| l.unwrap());

    for l in res {
        println!("{}", l);
    }

    Ok(())
}
