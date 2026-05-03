use std::fs;

fn main() {
    println!("Hello, world!");

    let create_dir_result: Result<(), std::io::Error> = fs::create_dir("./data");
    if create_dir_result.is_ok() {
        println!("Created new data directory!")
    } else {
        println!("Some problem occured. {:?}", create_dir_result.err());
    }
}
