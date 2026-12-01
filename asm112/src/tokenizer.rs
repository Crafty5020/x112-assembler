use std::fs;
use std::path::Path;
use std::process;
use regex::Regex;
#[derive(Debug,Default)]
pub struct Tokenizer {
    current_input: Option<String>,
    pos: usize,
}
impl Tokenizer {
    // Read file and pass it to parse_program()
    pub fn tokenize_file(&mut self, file: &Path) {
        self.current_input =  Some(fs::read_to_string(file).unwrap_or_else(|err| {
            eprintln!("\x1b[91mError: Cannot open file: '{:?}': {}\x1b[0m",file,err);
            process::exit(1);
            }
        ));
    
        self.tokenize_program();
        self.current_input = None
    }

    // Parse a program
    fn tokenize_program(&mut self) {
        self.skip()
    }

    fn skip(&mut self) {
        let input = self.current_input.as_deref().unwrap_or_else(|| {
            eprintln!("\x1b[91mError: Couldn't unwrap to skip whitespace\x1b[0m");
            process::exit(1);
        });
        let remaining = &input[self.pos..];

        let ws_re = Regex::new(r"^\s+").unwrap();
        let line_comment_re = Regex::new(r"^(#|//|;)[^\n]*").unwrap();
        let block_comment_re = Regex::new(r"(?s)^/\*.*?\*/").unwrap();

        loop {
            if let Some(mat) = ws_re.find(remaining) {
                self.pos += mat.end();
                continue;
            } 
            if let Some(mat) = line_comment_re.find(remaining) {
                self.pos += mat.end();
                continue;
            }
            if let Some(mat) = block_comment_re.find(remaining) {
                self.pos += mat.end();
                continue;
            }
            break;
        }

        println!("{:#?}",self.current_input);
    }
}