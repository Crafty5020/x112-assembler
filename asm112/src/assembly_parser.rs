use std::fs;
use std::path::Path;
use std::process;

#[derive(Debug,Default)]
pub struct AssemblyParser {
    pub current_input: Option<String>,
}
impl AssemblyParser {
    // Read file and pass it to parse_program()
    pub fn parse_file(&mut self, file: &Path) {
        self.current_input =  Some(fs::read_to_string(file).unwrap_or_else(|err| {
            eprintln!("\x1b[91mCannot open file: '{:?}': {}\x1b[0m",file,err);
            process::exit(1);
            }
        ));
    
        self.parse_program();
        self.current_input = None
    }

    // Parse a program
    fn parse_program(&mut self) {
        
    }
}