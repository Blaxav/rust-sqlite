#[derive(PartialEq)]
pub enum CommandResult {
    SUCCESS,
    FAILURE,
    UNRECOGNIZED,
}

#[derive(Debug)]
pub struct Email(String);

impl Email {
    pub fn new(val: String) -> Self {
        return Email(val);
    }

    fn as_bytes(&self) -> &[u8] {
        return self.0.as_bytes();
    }
}

#[derive(Debug)]
pub struct Row {
    id: u32,
    username: String,
    email: Email,
}

impl Row {
    pub fn new(id: u32, username: String, email: Email) -> Self {
        return Row {
            id: id,
            username: username,
            email: email,
        };
    }

    /// Converts a Row into its compact byte representation
    /// id can be represented as 4 u8 elements
    /// username as 32 u8 elements (max size 32 chars)
    /// email as 255 u8 elements (max size 255 chars)
    ///
    /// Result is the compact vec[<..id..> <..u8 username..> <..u8 email..>]
    /// of size 4 + 32 + 255 = 291
    pub fn to_bytes(&self) -> [u8; 291] {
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

/// We define a compact representation of a stored Row in bytes
const ID_SIZE: usize = 4;
const USERNAME_SIZE: usize = 32;
const EMAIL_SIZE: usize = 255;
const USERNAME_OFFSET: usize = ID_SIZE;
const EMAIL_OFFSET: usize = ID_SIZE + USERNAME_SIZE;
const ROW_SIZE: usize = ID_SIZE + USERNAME_SIZE + EMAIL_SIZE;

/// Page is defined as a 4096 bytes vector
/// so a page is a vector of at most 4096 u8 elements
/// u8 being a representation of a byte
const PAGE_SIZE: usize = 4096;

#[derive(Debug)]
pub struct Page {
    data: [u8; PAGE_SIZE],
    nbr_elements: u32,
}

impl Page {
    fn new() -> Self {
        return Self {
            data: [0; PAGE_SIZE],
            nbr_elements: 0,
        };
    }

    fn max_elements(&self) -> u32 {
        return (PAGE_SIZE / ROW_SIZE).try_into().unwrap();
    }

    fn is_full(&self) -> bool {
        return self.nbr_elements == self.max_elements();
    }

    fn insert(&mut self, row_bytes: [u8; ROW_SIZE]) -> CommandResult {
        if self.nbr_elements >= self.max_elements() {
            println!("Max page size reached, unable to insert");
            return CommandResult::FAILURE;
        }

        self.data
            [ROW_SIZE * self.nbr_elements as usize..ROW_SIZE * (self.nbr_elements + 1) as usize]
            .copy_from_slice(&row_bytes);
        self.nbr_elements += 1;
        return CommandResult::SUCCESS;
    }

    fn get_id_slice(&self, row_nbr: usize) -> [u8; ID_SIZE] {
        let row_offset = row_nbr * ROW_SIZE;
        return self.data[row_offset..row_offset + ID_SIZE]
            .try_into()
            .unwrap();
    }

    fn get_username_slice(&self, row_nbr: usize) -> &[u8] {
        let row_offset = row_nbr * ROW_SIZE;
        // Return the slice of data to the left of the first \0 char, which is assumed to be
        // only present for NULL data
        return &self.data
            [row_offset + USERNAME_OFFSET..row_offset + USERNAME_OFFSET + USERNAME_SIZE]
            .split(|&b| b == 0)
            .next()
            .unwrap();
    }

    fn get_email_slice(&self, row_nbr: usize) -> &[u8] {
        let row_offset = row_nbr * ROW_SIZE;
        // Return the slice of data to the left of the first \0 char, which is assumed to be
        // only present for NULL data
        return &self.data[row_offset + EMAIL_OFFSET..row_offset + EMAIL_OFFSET + EMAIL_SIZE]
            .split(|&b| b == 0)
            .next()
            .unwrap();
    }

    fn deserialize_row(&self, row_nbr: usize) -> Row {
        return Row {
            id: u32::from_le_bytes(self.get_id_slice(row_nbr)),
            username: String::from_utf8(self.get_username_slice(row_nbr).to_vec()).unwrap(),
            email: Email(String::from_utf8(self.get_email_slice(row_nbr).to_vec()).unwrap()),
        };
    }

    fn select(&self) -> CommandResult {
        for row_nbr in 0..self.nbr_elements {
            let row = self.deserialize_row(row_nbr as usize);
            println!("{row:?}")
        }

        CommandResult::SUCCESS
    }
}

#[derive(Debug)]
pub struct Table {
    data: Vec<Page>,
    nbr_elements: u32,
}

impl Table {
    pub fn new() -> Self {
        return Table {
            data: Vec::new(),
            nbr_elements: 0,
        };
    }

    pub fn insert(&mut self, row_bytes: [u8; ROW_SIZE]) -> CommandResult {
        // Handle the case where a new Page has to be added to the table:
        // empty database or full page
        if self.data.last().is_none() || self.data.last().unwrap().is_full() {
            self.data.push(Page::new());
        }

        let result = self.data.last_mut().unwrap().insert(row_bytes);
        if result == CommandResult::SUCCESS {
            self.nbr_elements += 1;
        }
        return result;
    }

    pub fn select(&self) -> CommandResult {
        for page in self.data.iter() {
            let res = page.select();

            // Global fail at first failure
            if res != CommandResult::SUCCESS {
                return res;
            }
        }
        return CommandResult::SUCCESS;
    }
}
