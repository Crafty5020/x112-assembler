use regex::Regex;
use std::fs;
use std::path::Path;
use std::process;
#[derive(Debug, Default)]
pub struct Tokenizer {
    current_input: Option<String>,
    pos: usize,
}
impl Tokenizer {
    // Read file and pass it to parse_program()
    pub fn tokenize_file(&mut self, file: &Path) {
        self.current_input = Some(fs::read_to_string(file).unwrap_or_else(|err| {
            eprintln!(
                "\x1b[91mError: Cannot open file: '{:?}': {}\x1b[0m",
                file, err
            );
            process::exit(1);
        }));

        self.tokenize_program();
        self.current_input = None
    }

    // Parse a program
    fn tokenize_program(&mut self) {
        self.skip();
        println!("Tokenizing program: {:?}", self.current_input);
    }

    fn skip(&mut self) {
        let ws_re = Regex::new(r"^\s+").unwrap();
        let line_comment_re = Regex::new(r"^(#|//|;)[^\n]*").unwrap();
        let block_comment_re = Regex::new(r"(?s)^/\*.*?\*/").unwrap();
        
        if let Some(input) = &mut self.current_input {
            loop {
                if let Some(end) = self.comsume_regex(ws_re, input) {
                    input.drain(..end);
                    self.pos += end;
                    continue;
                }
                if let Some(end) = self.comsume_regex(line_comment_re, input) {
                    input.drain(..end);
                    self.pos += end;
                    continue;
                }
                if let Some(end) = self.comsume_regex(block_comment_re, input) {
                    input.drain(..end);
                    self.pos += end;
                    continue;
                }
                break;
            }
        }
    }

    // Consume regex and return the end position of the match
    fn comsume_regex(&self,&regex: Regex,input: impl AsRef<str>) -> Option<usize> {
        let input = input.as_ref();
        if let Some(match_) = regex.find(input) {
            return Some(match_.end());
        } else {
            return None;
        }
    }
}
