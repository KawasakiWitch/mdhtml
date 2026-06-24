use crate::TokenKind::{Emphasis, Header};

#[derive(Debug)]
enum TokenKind {
    Header(String, usize), // #~ The usize says how many # exist, which determines the kind of header.
    Break,                 // '  '
    Emphasis(String, usize), // String is the text, usize is the length. We decide what kind of
    // emphasis based on the usize
    //Bold(String, usize),   // ** ** . String is the text, and usize is the length.
    //Italic(String, usize), // * *
    //BoldItalic(String, usize), // *** ***
    //Ordered(String, usize, usize), // 1., 2., ~. Usize values should be start line and end line.
    Unordered(usize, usize), // * . Same as above.
    Newline,                 // \n Will need this for <p>
    Paragraph(String), // Contains a String of any length, will use the String later to add <p> and
                       // </p> at the beginning and end.
}

#[derive(Debug)]
struct SpentToken {
    token: TokenKind,
    col: usize,
    line: usize,
}

#[derive(Debug)]
struct Lexer {
    input: Vec<u8>,
    pos: usize,
    col: usize,
    line: usize,
}

impl Lexer {
    fn new(input: &str) -> Lexer {
        Lexer {
            input: input.as_bytes().to_vec(),
            pos: 0,
            col: 1,
            line: 1,
        }
    }

    fn current(&self) -> Option<u8> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        if self.pos < self.input.len() {
            if self.input[self.pos] == b'\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
            self.pos += 1;
        }
    }

    // Can be used to spot <br>
    fn peak(&self) -> Option<u8> {
        if self.pos + 1 < self.input.len() {
            Some(self.input[self.pos + 1])
        } else {
            None
        }
    }

    fn tokenize(&mut self) -> Vec<SpentToken> {
        let mut tokens = Vec::new();

        while let Some(c) = self.current() {
            match c {
                // TODO Split off the whitespace to check for a <br>
                b'\t' | b'\r' => {
                    self.advance();
                }
                b'\n' => {
                    tokens.push(SpentToken {
                        token: TokenKind::Newline,
                        col: self.col,
                        line: self.line,
                    });
                    self.advance();
                }
                b'a'..=b'z' | b'A'..=b'Z' => {
                    let (para, col, line) = self.read_para();
                    tokens.push(SpentToken {
                        token: TokenKind::Paragraph(para),
                        col,
                        line,
                    });
                }
                b'0'..=b'9' => {
                    // TODO Check if list or text
                    // if self.peak == . then list, else text
                    if self.is_ordered() {
                        todo!()
                    } else {
                        // just read_para??
                        let (para, col, line) = self.read_para();
                        tokens.push(SpentToken {
                            token: TokenKind::Paragraph(para),
                            col,
                            line,
                        });
                    }
                }
                // Checks if whitespace is end of line or a linebreak.
                b' ' => {
                    // TODO Make sure this doesn't crash.
                    // TODO Make sure this actually works.
                    match self.peak().unwrap_or(b'\0') {
                        b' ' => {
                            tokens.push(SpentToken {
                                token: TokenKind::Break,
                                col: self.col,
                                line: self.line,
                            });
                            self.advance();
                        }
                        _ => self.advance(),
                    }
                }
                // Checks if unordered list or bold/bold italic.
                // For now, we hard check for formatting.
                // If a * is followed by whitespace, it is a list.
                // If not, it is bold/italic/bold italic.
                // Emphasis markers *are not* followed by whitespace *no matter what*
                b'*' => {
                    // TODO Make sure this actually works.
                    if self.peak().unwrap() == b' ' {
                        // unordered list
                    } else {
                        // emphasis
                        let (text, count, col, line) = self.get_emphasis();
                        tokens.push(SpentToken {
                            token: Emphasis(text, count),
                            col,
                            line,
                        });
                    }
                }

                // b'+' | 'b-' TODO Add this later!!
                b'#' => {
                    let (text, count, col, line) = self.get_header();
                    tokens.push(SpentToken {
                        token: Header(text, count),
                        col,
                        line,
                    });
                }
                _ => panic!("Unknown character detected in header!"),
            }
        }

        tokens
    }

    fn read_para(&mut self) -> (String, usize, usize) {
        let line_start = self.line;
        let col_start = self.col;

        let mut words = String::new();

        while let Some(c) = self.current() {
            if c.is_ascii_alphabetic() || c.is_ascii_digit() {
                words.push(c as char);
                self.advance();
            } else {
                break;
            }
        }

        (words, col_start, line_start)
    }

    // TODO How do we ignore or handle the ending emphasis markdown tag???
    // if self.prev == ' ', break?
    fn get_emphasis(&mut self) -> (String, usize, usize, usize) {
        let mut star = String::new();
        let mut text = String::new();

        let start_col = self.col;
        let start_line = self.line;

        let mut delimiter = 0;

        while let Some(e) = self.current() {
            match e {
                b'*' => {
                    star.push(e as char);
                    self.advance();
                }
                b'\n' => break,
                _ => {
                    // Track delimiters, if * count is equal to stars.len(), we're good
                    // TODO New idea, if  star.len() isnt 1, 2, or 3, panic LMAO
                    if self.peak() == Some(b'*') {
                        delimiter += 1; // This doesn't even work
                        self.advance();
                    } else {
                        text.push(e as char);
                        self.advance();
                    }
                }
            }
        }
        println!("Delimiter {delimiter}");
        let count = star.len() / 2;

        // Please don't look at this!
        if count == 1 || count == 2 || count == 3 {
            (text, count, start_col, start_line)
        } else {
            panic!(
                "Error at line: {}, col: {}: mismatched emphasis declaration.",
                start_line, start_col
            );
        }
    }

    // Just gets the number of # to determine header type. We parse later.
    fn get_header(&mut self) -> (String, usize, usize, usize) {
        let line_start = self.line;
        let col_start = self.col;

        let mut hashes = String::new();
        let mut text = String::new();

        while let Some(h) = self.current() {
            match h {
                b'#' => {
                    hashes.push(h as char);
                    self.advance();
                }
                b'\n' => {
                    break;
                }
                _ => {
                    // TODO Replicate the check we do in emphasis
                    text.push(h as char);
                    self.advance();
                }
            }
        }

        //while let Some(h) = self.current() {
        //    if h == b'#' {
        //        hashes.push(h as char);
        //        self.advance();
        //    } else {
        //        break;
        //    }
        //}

        let count = hashes.len();
        (text, count, col_start, line_start)
    }

    fn is_ordered(&self) -> bool {
        if self.peak().unwrap() == b'.' {
            true
        } else {
            false
        }
    }

    fn get_list(&mut self) -> (String, usize, usize) {
        let start_line = self.line;
        let start_col = self.col;
        // TODO replace 0
        let end_line = 0;
        let mut text = String::new();

        while let Some(l) = self.current() {
            match l {
                b' ' | b'\t' => self.advance(),
                // if number with dot, advance
                // if other list character, advance
                // if anything else, push
                //b'a'..=b'z' | b'A'..=b'Z' => {
                //    text.push(l as char);
                //}
                //b'1'..=b'0' => {
                //    text.push(l as char);
                //}
                _ => {
                    text.push(l as char);
                }
            }
        }

        (text, start_line, end_line)
    }
}

// TODO Do we need a parser? Or can we just read the tokens?
#[derive(Debug)]
struct Parser {
    tokens: Vec<SpentToken>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<SpentToken>) -> Parser {
        Parser { tokens, pos: 0 }
    }

    fn current(&self) -> Option<&SpentToken> {
        if self.pos < self.tokens.len() {
            Some(&self.tokens[self.pos])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    // TODO Finish this mess and then see what it produces!!
    fn parse_tokens(&mut self) {
        let mut parsed_text: Vec<String> = Vec::new();

        while let Some(t) = self.current() {
            match &t.token {
                // TODO Figure something out!
                // TODO I think we can add tags to the start and end of the strings?
                Header(_, _) => todo!(),
                TokenKind::Break => todo!(),
                TokenKind::Unordered(_, _) => todo!(),
                TokenKind::Emphasis(_, _) => todo!(),
                TokenKind::Newline => todo!(),
                TokenKind::Paragraph(p) => {
                    let mut copy = p.clone();
                    copy = new_para(&copy);
                    parsed_text.push(copy);
                }
            }
        }
    }
}

// TODO Move to parser?
fn new_para(copy: &str) -> String {
    let prep = "<p>";
    let app = "</p>";
    let mut full = String::new();
    full.push_str(prep);
    full.push_str(copy);
    full.push_str(app);
    full
}

fn import_file_text() {
    todo!()
}

fn main() {
    //let markdown = String::from("### Hello, world!\n");
    //let markdown = String::from("***I am emphasis!");
    let markdown = String::from("# Hello, world!\n ***I am an emphasis!***");

    let mut lex = Lexer::new(&markdown);
    let tokens = lex.tokenize();

    println!("{:?}", tokens);
}

#[cfg(test)]
pub mod tests {
    use crate::*;

    fn test_header() {
        let markdown = String::from("# Hello, world!\n");

        let mut lex = Lexer::new(&markdown);
        let tokens = lex.tokenize();

        // TODO How do we test this
    }
}
