use std::fs;
use std::path::Path;
use std::process;
#[derive(Debug,Default)]
pub struct Tokenizer {
    pub current_input: Option<String>,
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
        let _input = self.current_input.as_deref().unwrap_or_else(|| {
            eprintln!("\x1b[91mError: Couldn't unwrap to skip whitespace\x1b[0m");
            process::exit(1);
        });

        // TODO
        if remaining.starts_with(char::is_whitespace) {
            let ws_len = remaining.len() - remaining.trim_start().len();
            self.pos += ws_len;
        } else if remaining.starts_with(';') {
            // Skip comment until newline
            let end = remaining.find('\n').unwrap_or(remaining.len());
            self.pos += end;

        println!("{:#?}",self.current_input);
    }
}