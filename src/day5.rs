pub fn part1() {
    let buttons = {
        let mut parser = parser::Parser::new();
        parser.add_source(&std::fs::read("./data/day5_input.txt").unwrap());
        // parser.parse_program();
        // parser.buttons().to_vec()
    };
}

mod parser {
    pub struct Parser {
        tokens: Vec<Token>,
        cursor: usize,
        buttons: Vec<Button>,
    }
    impl Parser {
        pub fn new() -> Self {
            let tokens = Vec::new();
            let cursor = 0;
            let buttons = Vec::new();
            Self {
                tokens,
                cursor,
                buttons,
            }
        }
        pub fn add_source(&mut self, source: &[u8]) {
            let mut index: usize = 0;
            let mut tokens = Vec::new();
            loop {
                let Some(&next_char) = source.get(index) else {
                    break;
                };
                match next_char {
                    b'[' => {
                        tokens.push(Token::BracketOpen);
                        index += 1;
                    }
                    b']' => {
                        tokens.push(Token::BracketClose);
                        index += 1;
                    }
                    b'*' => {
                        tokens.push(Token::Asterisk);
                        index += 1;
                    }
                    b'/' => {
                        tokens.push(Token::Slash);
                        index += 1;
                    }
                    b'-' => {
                        assert_eq!(source.get(index + 1).copied(), Some(b'>'));
                        tokens.push(Token::Arrow);
                        index += 2;
                    }
                    b'o' => {
                        assert_eq!(source.get(index + 1..=index + 2), Some(b"ct".as_slice()));
                        tokens.push(Token::Oct);
                        index += 3;
                    }
                    b'b' => {
                        assert_eq!(source.get(index + 1..=index + 3), Some(b"ksp".as_slice()));
                        tokens.push(Token::Bksp);
                        index += 4;
                    }
                    b'0'..=b'9' => {
                        let mut digit_count = 0;
                        while let Some(&_c @ b'0'..=b'9') = source.get(index + digit_count) {
                            digit_count += 1;
                        }
                        let digits = &source[index..index + digit_count];
                        let number = str::from_utf8(digits).unwrap().parse().unwrap();
                        tokens.push(Token::Number(number));
                        index += digit_count;
                    }
                    b' ' => {
                        index += 1;
                    }
                    b'\n' => {
                        index += 1;
                    }
                    _ => panic!(
                        "illegal character: source[{index}] -> {}",
                        next_char as char
                    ),
                }
            }
            self.tokens.extend(tokens);
        }
        pub fn buttons(&self) -> &[Button] {
            &self.buttons
        }
        pub fn tokens(&self) -> &[Token] {
            &self.tokens
        }

        // --

        pub fn parse_program(&mut self) {
            todo!()
        }

        // --

        fn error(&self, msg: &str) {
            panic!("parse error: {msg}")
        }
        fn consume(&mut self) {
            self.cursor += 1;
        }
        fn peek(&self, n: usize) -> Token {
            todo!();
        }
    }

    #[derive(Debug, Clone)]
    pub enum Button {
        Append(i64),
        Multiply(i64),
        Divide(i64),
        Replace(i64, i64),
        Octify,
        Backspace,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Token {
        BracketOpen,
        BracketClose,
        Asterisk,
        Slash,
        Arrow,
        Oct,
        Bksp,
        Number(i64),
    }
}
