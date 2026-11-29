use std::io::BufWriter;
use std::path::Path;
use std::fs;
use std::env;

use timer::timer::Time;


const FILE_PATH:&'static str = "~/study/studyTimes.json";

fn main() {

    let args = env::args().collect::<Vec<String>>();

    if args.len() != 2 {
        eprintln!("Usage: {} <command>", args[0]);
        eprintln!("Commands: start, view");
        std::process::exit(1);
    }

    let command = &args[1];

    let expanded_path = shellexpand::tilde(FILE_PATH).to_string();
    let path = Path::new(&expanded_path);
     if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("Failed to create todo directory");
    }

    let file = fs::OpenOptions::new()
    .create(true)
    .write(true)
    .open(path)
    .expect("Failed to initialize the JSON file");

    match command.as_str()   {
        "start" => {
            let time = timer::timer::Time::run_timer();
            let write_file = BufWriter::new(file);
            match time.write_time_to_file(write_file){
                Ok(()) => {
                    println!("Result {}",time);
                }
                Err(err) => {
                    eprintln!("Unexpected error occurred writing time to file {}",err);
                    eprintln!("Result {}",time);
                    panic!("program terminating");

                }
            }
        },
        "view" => {
            let contents = fs::read_to_string(path).expect("Failed to read the JSON file");
            println!("{}", contents);
        },
        _ => {
            eprintln!("Unknown command: {}", command);
            eprintln!("Commands: start, view");
            std::process::exit(1);
        }
    }




}




