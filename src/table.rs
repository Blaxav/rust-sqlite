use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;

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
pub const PAGE_SIZE: usize = 700;

#[derive(Debug, Clone)]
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

    /// Instanciate a Page from a buffe of the right size for a Page.
    pub fn from_buf(page_buf: [u8; PAGE_SIZE]) -> Self {
        return Self {
            data: page_buf,
            nbr_elements: Self::max_elements(),
        };
    }

    fn max_elements() -> u32 {
        return (PAGE_SIZE / ROW_SIZE).try_into().unwrap();
    }

    fn is_full(&self) -> bool {
        return self.nbr_elements == Self::max_elements();
    }

    fn insert(&mut self, row_bytes: [u8; ROW_SIZE]) -> CommandResult {
        if self.nbr_elements >= Self::max_elements() {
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

/// Pager serves as interface to the database itself,
/// retrieving page from DB file or interacting with it
///  when needed.
#[derive(Debug, Clone)]
pub struct Pager {
    path: PathBuf,
    cache: HashMap<u64, Page>,
    total_pages: u64,
}

impl Pager {
    /// Perform a first check of the database file to know the containing number of pages.
    /// For now, panic if the database does not exist. In the future, we will create
    /// a new DB file in this case.
    pub fn new(path: PathBuf) -> Self {
        let file = File::open(path.clone()).unwrap();

        // 1. File size
        let file_size = file.metadata().unwrap().len();
        println!("File size: {file_size} bytes");

        return Pager {
            path: path,
            cache: HashMap::new(),
            total_pages: file_size / PAGE_SIZE as u64,
        };
    }

    /// For now this returns a buffer of size <= requested size, meaning if the file is shorter than
    /// requested this does not raises an Error. It should in the future, because this means the database
    /// file is corrupted, or at least have an unexpected shape.
    fn read_from_offset(&self, offset: u64, size: usize) -> io::Result<Vec<u8>> {
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(offset))?;

        let mut buffer = vec![0u8; size];
        let bytes_read = file.read(&mut buffer)?;

        // `read()` can return fewer bytes than requested
        buffer.truncate(bytes_read);

        Ok(buffer)
    }

    /// Returns page from cache, of read it from file and update cache.
    /// If index is unknown and DB file does not contain this page, returns None.
    /// Use a self mutable reference to update the cache
    pub fn get_page_mut(&mut self, page_id: u64) -> Option<&mut Page> {
        if self.cache.get(&page_id).is_some() {
            return self.cache.get_mut(&page_id);
        }

        let page_offset = page_id * PAGE_SIZE as u64;
        match self.read_from_offset(page_offset, PAGE_SIZE) {
            Err(_) => return None,
            Ok(buff_val) => {
                self.cache
                    .insert(page_id, Page::from_buf(buff_val.try_into().unwrap()));
                return self.cache.get_mut(&page_id);
            }
        }
    }

    pub fn get_page(&mut self, page_id: u64) -> Option<&Page> {
        if self.cache.get(&page_id).is_some() {
            return self.cache.get(&page_id);
        }

        let page_offset = page_id * PAGE_SIZE as u64;
        match self.read_from_offset(page_offset, PAGE_SIZE) {
            Err(_) => return None,
            Ok(buff_val) => {
                self.cache
                    .insert(page_id, Page::from_buf(buff_val.try_into().unwrap()));
                return self.cache.get(&page_id);
            }
        }
    }

    pub fn get_last(&mut self) -> Option<&Page> {
        return self.get_page(self.total_pages);
    }

    pub fn get_last_mut(&mut self) -> Option<&mut Page> {
        return self.get_page_mut(self.total_pages);
    }

    pub fn add_empty_page(&mut self) -> () {
        self.cache.insert(self.total_pages + 1, Page::new());
        self.total_pages += 1;
        return;
    }
}

#[derive(Debug)]
pub struct Table {
    pager: Pager,
    nbr_elements: u32,
}

impl Table {
    pub fn new(path_buf: PathBuf) -> Self {
        return Table {
            pager: Pager::new(path_buf),
            nbr_elements: 0,
        };
    }

    pub fn insert(&mut self, row_bytes: [u8; ROW_SIZE]) -> CommandResult {
        // Handle the case where a new Page has to be added to the table:
        // empty database or full page
        if self.pager.get_last().is_none() || self.pager.get_last().unwrap().is_full() {
            self.pager.add_empty_page();
        }

        let result = self.pager.get_last_mut().unwrap().insert(row_bytes);
        if result == CommandResult::SUCCESS {
            self.nbr_elements += 1;
        }
        return result;
    }

    pub fn select(&mut self) -> CommandResult {
        for page_id in 1..self.pager.total_pages {
            let page_res = self.pager.get_page(page_id);

            match page_res {
                None => {
                    println!("ERROR: Unable to retrieve existing page");
                    return CommandResult::FAILURE;
                }
                Some(page) => {
                    let res = page.select();

                    // Global fail at first failure
                    if res != CommandResult::SUCCESS {
                        return res;
                    }
                }
            }
        }
        return CommandResult::SUCCESS;
    }
}
