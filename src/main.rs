use std::io::{self, Write};

fn print_prompt() -> () {
    print!("db > ");
    io::stdout().flush().unwrap();
}

fn parse_buffer(buffer: &String) {
    if buffer == ".exit" {
        println!("Exit program, ciao.");
        std::process::exit(0);
    } else {
        println!("Unknown recognized command {buffer}");
    }
}

fn main() {
    //  buffer to get line content
    let mut buffer = String::with_capacity(2048);

    loop {
        print_prompt();

        let _ = io::stdin().read_line(&mut buffer);

        let trimmed = buffer.trim().to_string();

        parse_buffer(&trimmed);

        buffer.clear();
    }
}
