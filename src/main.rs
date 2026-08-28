use std::io::{self, Write};

fn print_prompt() -> () {
    print!("db > ");
    io::stdout().flush().unwrap();
}

#[derive(Debug)]
struct Email(String);

#[derive(Debug)]
struct Row {
    id: u32,
    username: String,
    email: Email,
}

enum CommandResult {
    FAILURE,
    UNRECOGNIZED,
}

fn execute_metacommand(buffer: &String) -> CommandResult {
    if buffer == ".exit" {
        println!("Exit program, ciao.");
        std::process::exit(0);
    }

    println!("Unrecognized metacommand. Try again.");
    return CommandResult::UNRECOGNIZED;
}

fn parse_buffer(buffer: &String) -> CommandResult {
    // Check for metacommand
    if buffer.starts_with(".") {
        return execute_metacommand(buffer);
    }

    if buffer.starts_with("insert") {
        println!("insert detected");
        return execute_insert(buffer);
    } else if buffer.starts_with("select") {
        println!("select detected");
        return execute_select(buffer);
    }

    println!("Unknown recognized command {buffer}");
    return CommandResult::UNRECOGNIZED;
}

/// Insert a line in our unique table defined by the Schema of struct Row
fn execute_insert(buffer: &String) -> CommandResult {
    let splitted: Vec<&str> = buffer.split(" ").collect();

    let row: Row = Row {
        id: splitted[1].parse().unwrap(),
        username: splitted[2].to_string(),
        email: Email(splitted[3].to_string()),
    };

    println!("{row:?}");

    return CommandResult::FAILURE;
}

fn execute_select(buffer: &String) -> CommandResult {
    return CommandResult::FAILURE;
}

fn main() {
    //  buffer to get line content
    let mut buffer = String::with_capacity(2048);

    loop {
        print_prompt();

        let _ = io::stdin().read_line(&mut buffer);

        let trimmed_buffer = buffer.trim().to_string().to_lowercase();

        let _ = parse_buffer(&trimmed_buffer);

        buffer.clear();
    }
}
