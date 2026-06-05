use std::{env,fs};

fn main() {
    let args:Vec<String> = env::args().collect();

    let query = &args[1];
    let file_path = &args[2];

    print!("Searching for {query} \nFrom the File {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been abel to read the file");

    print!("The Contents of the file:\n{contents}");
    
}
