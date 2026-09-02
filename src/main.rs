mod table;
use std::{
    io::{self, Write},
    path::PathBuf,
    str::FromStr,
};

use table::{CommandResult, Email, Row, Table};

fn print_prompt() -> () {
    print!("db > ");
    io::stdout().flush().unwrap();
}

fn execute_metacommand(buffer: &String) -> CommandResult {
    if buffer == ".exit" {
        println!("Exit program, ciao.");
        std::process::exit(0);
    }

    println!("Unrecognized metacommand. Try again.");
    return CommandResult::UNRECOGNIZED;
}

fn parse_buffer(buffer: &String, table: &mut Table) -> CommandResult {
    // Check for metacommand
    if buffer.starts_with(".") {
        return execute_metacommand(buffer);
    }

    if buffer.starts_with("insert") {
        println!("insert detected");
        return execute_insert(buffer, table);
    } else if buffer.starts_with("select") {
        println!("select detected");
        return execute_select(buffer, table);
    }

    println!("Unknown recognized command {buffer}");
    return CommandResult::UNRECOGNIZED;
}

/// Insert a line in our unique table defined by the Schema of struct Row
fn execute_insert(buffer: &String, table: &mut Table) -> CommandResult {
    let splitted: Vec<&str> = buffer.split(" ").collect();

    if splitted.len() != 4 {
        println!("Expected 3 args for an insert, ignoring statement");
        return CommandResult::FAILURE;
    }

    let row = Row::new(
        splitted[1].parse().unwrap(),
        splitted[2].to_string(),
        Email::new(splitted[3].to_string()),
    );

    let row_bytes = row.to_bytes();
    let res = table.insert(row_bytes);

    match res {
        CommandResult::SUCCESS => {
            println!("Inserted in table, new state:");
            println!("{table:?}");
        }
        _ => {}
    }
    return res;
}

/// Execute a SELECT statement on a Table
/// Currently, _buffer containing SQL is not parsed, select shows all the data for the table
fn execute_select(_buffer: &String, table: &mut Table) -> CommandResult {
    return table.select();
}

fn main() {
    //  buffer to get line content
    let mut buffer = String::with_capacity(2048);
    let path_buffer = PathBuf::from_str("db.xav").unwrap();

    let mut table = Table::new(path_buffer);

    loop {
        print_prompt();

        let _ = io::stdin().read_line(&mut buffer);

        let trimmed_buffer = buffer.trim().to_string().to_lowercase();

        let cmd_res = parse_buffer(&trimmed_buffer, &mut table);
        match cmd_res {
            CommandResult::FAILURE => {
                println!("Failed to execute command");
            }
            CommandResult::SUCCESS => {
                println!("Command executed successfully");
            }
            CommandResult::UNRECOGNIZED => {
                println!("Unrecognized command");
            }
        }

        buffer.clear();
    }
}
