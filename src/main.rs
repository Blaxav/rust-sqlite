use std::{
    io::{self, Write},
    str::Bytes,
};

/// We define a compact representation of a stored Row in bytes
const ID_SIZE: usize = 4;
const USERNAME_SIZE: usize = 32;
const EMAIL_SIZE: usize = 255;
const EMAIL_OFFSET: usize = ID_SIZE + USERNAME_SIZE;

/// Page is defined as a 4096 bytes vector
/// so a page is a vector of at most 4096 u8 elements
/// u8 being a representation of a byte
const PAGE_SIZE: u32 = 4096;

fn print_prompt() -> () {
    print!("db > ");
    io::stdout().flush().unwrap();
}

#[derive(Debug)]
struct Email(String);

impl Email {
    fn as_bytes(&self) -> &[u8] {
        return self.0.as_bytes();
    }
}

#[derive(Debug)]
struct Row {
    id: u32,
    username: String,
    email: Email,
}

impl Row {
    /// Converts a Row into its compact byte representation
    /// id can be represented as 4 u8 elements
    /// username as 32 u8 elements (max size 32 chars)
    /// email as 255 u8 elements (max size 255 chars)
    ///
    /// Result is the compact vec[<..id..> <..u8 username..> <..u8 email..>]
    /// of size 4 + 32 + 255 = 291
    fn to_bytes(&self) -> [u8; 291] {
        let mut result: [u8; 291] = [0; 291];

        result[..ID_SIZE].copy_from_slice(&self.id.to_le_bytes());

        let username_generated_bytes = self.username.as_bytes();
        let username_generated_end = ID_SIZE + username_generated_bytes.len();
        result[ID_SIZE..username_generated_end].copy_from_slice(username_generated_bytes);

        let email_generated_bytes = self.email.as_bytes();
        let email_generated_end = EMAIL_OFFSET + email_generated_bytes.len();
        result[EMAIL_OFFSET..email_generated_end].copy_from_slice(email_generated_bytes);
        return result;
    }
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

    if splitted.len() > 4 {
        println!("Too many args for inserting a row");
        return CommandResult::FAILURE;
    }

    let row: Row = Row {
        id: splitted[1].parse().unwrap(),
        username: splitted[2].to_string(),
        email: Email(splitted[3].to_string()),
    };

    println!("{row:?}");
    let row_bytes = row.to_bytes();
    println!("{row_bytes:?}");
    println!("Success in parsing but insert not implemented, too bad buddy");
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
