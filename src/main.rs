use std::{env, fs, process};

fn clean(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut paragraphs = Vec::new();
    for block in text.split("\n\n") {
        let mut result = String::new();
        for line in block.lines() {
            let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
            if line.is_empty() {
                continue;
            }
            if result.ends_with('-') {
                result.pop(); // rejoin a split word
            } else if !result.is_empty() {
                result.push(' ');
            }
            result.push_str(&line);
        }
        if !result.is_empty() {
            paragraphs.push(result);
        }
    }
    paragraphs.join("\n\n")
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: textfix <file.txt>");
        process::exit(1);
    }
    match fs::read_to_string(&args[1]) {
        Ok(text) => println!("{}", clean(&text)),
        Err(e) => {
            eprintln!("Could not read file: {e}");
            process::exit(1);
        }
    }
}