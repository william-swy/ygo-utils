use std::{collections::HashSet, fs};

// Mainly used for removing dedupe pack names in the input file used for `crafting`
// Also preserves the order in which the packs are listed in the input file
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(short, long)]
    file: Option<String>
}

fn main() {
    let cli = Cli::parse();

    if let Some(path) = cli.file {
        match fs::read_to_string(&path)  {
            Ok(content) => {
                let input_lines = content.lines();

                let mut output = Vec::<&str>::new();

                let mut seen_lines = HashSet::<&str>::new();

                for line in input_lines {
                    if !seen_lines.contains(line) {
                        output.push(line);
                        seen_lines.insert(line);
                    }
                }

                match fs::write(&path, output.join("\n")) {
                    Ok(_) => println!("Updated {}", &path),
                    Err(e) => println!("Could not write to {} : {}", &path, e),
                }
            },
            Err(e) => {
                println!("Could not read {} : {}", &path,  e);
            },
        }
    } else {
        println!("No file given");
    }
}