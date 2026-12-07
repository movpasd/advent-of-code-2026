use itertools::Itertools;

pub fn part1() {
    let buttons = {
        let mut parser = parser::Parser::new();
        parser.add_source(&std::fs::read("./data/day5_input.txt").unwrap());
        parser.consume_program();
        parser.buttons().to_vec()
    };
    let buttons_str = buttons.iter().map(|b| b.to_string()).join(" ");
    println!("buttons: {buttons_str}");
    let mut reachable_numbers: std::collections::HashMap<i64, String> =
        std::collections::HashMap::new();
    for combo_length in 1..=3 {
        println!("-- combo_length={combo_length} --");
        for combo in itertools::repeat_n(buttons.iter(), combo_length).multi_cartesian_product() {
            let sequence = combo.iter().map(|b| b.to_string()).join("\t");

            let mut current_value = 0;
            for &button in combo.iter() {
                current_value = hit_button(button, current_value, i64::MAX);
            }
            let output = current_value;
            reachable_numbers.entry(output).or_insert(sequence.clone());

            println!("{sequence}\t -> {output}");
        }
    }
    println!();
    for (output, sequence) in reachable_numbers.iter().sorted() {
        println!("{output}:\t {sequence}");
    }
    println!();
    let total: i64 = reachable_numbers.iter().map(|(n, _)| n).sum();
    println!("total: {total}");
}

pub fn part2() {
    let buttons = {
        let mut parser = parser::Parser::new();
        parser.add_source(&std::fs::read("./data/day5_input.txt").unwrap());
        parser.consume_program();
        parser.buttons().to_vec()
    };

    struct StackFrame {
        button_id: usize,
        value_after: i64,
    }

    let mut numbers_checked = std::collections::HashSet::<i64>::new();
    let mut numbers_to_check = Vec::<i64>::new();
    numbers_to_check.push(0);

    // this vec can be re-used since it's empty at the end of each iteration
    let mut new_numbers_to_check = Vec::<i64>::new();
    while !numbers_to_check.is_empty() {
        while let Some(number) = numbers_to_check.pop() {
            if numbers_checked.contains(&number) {
                continue;
            }
            for button in buttons.iter() {
                new_numbers_to_check.push(hit_button(button, number, 9999));
            }
            numbers_checked.insert(number);
        }
        numbers_to_check.append(&mut new_numbers_to_check);
    }
    let count: i64 = numbers_checked.iter().sum();
    println!("{count}");
}

#[derive(Debug, Clone)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octalify,
    Backspace,
}
impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(n) => write!(f, "[{n}]"),
            Button::Multiply(n) => write!(f, "[*{n}]"),
            Button::Divide(n) => write!(f, "[/{n}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Octalify => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]"),
        }
    }
}

fn hit_button(button: &Button, current_value: i64, display_max: i64) -> i64 {
    let next_value = match button {
        Button::Append(n) => current_value * 10 + n,
        Button::Multiply(n) => current_value * n,
        Button::Divide(n) => current_value.div_euclid(*n),
        Button::Replace(a, b) => {
            let (a, b) = (a.to_string(), b.to_string());
            let digits = current_value.to_string();
            let new_digits = digits.replace(&a, &b);
            new_digits.parse().unwrap()
        }
        Button::Octalify => {
            let octal_digits = format!("{:o}", current_value);
            octal_digits.parse().unwrap()
        }
        Button::Backspace => current_value.div_euclid(10),
    };
    if next_value > display_max {
        current_value
    } else {
        next_value
    }
}

mod parser {
    use super::Button;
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
            self.tokens.push(Token::Eof);
        }
        pub fn buttons(&self) -> &[Button] {
            &self.buttons
        }
        pub fn tokens(&self) -> &[Token] {
            &self.tokens
        }

        // --

        pub fn consume_program(&mut self) {
            loop {
                if self.button_starts() {
                    self.consume_button();
                } else if self.peek(0) == Some(Token::Eof) {
                    break;
                } else if self.peek(0) == None {
                    self.error("unexpected end of token stream");
                } else {
                    self.error(&format!("invalid token: {:?}", self.peek(0)));
                }
            }
        }

        fn button_starts(&self) -> bool {
            self.peek(0) == Some(Token::BracketOpen)
        }
        fn consume_button(&mut self) {
            self.consume_only(Token::BracketOpen);
            let button_start_token = self.consume();
            match button_start_token {
                Token::Number(n) => {
                    if self.peek(0) == Some(Token::Arrow) {
                        self.consume_only(Token::Arrow);
                        let replace_from = n;
                        let arrow_rhs = self.consume();
                        let Token::Number(replace_to) = arrow_rhs else {
                            self.error(&format!("invalid token for rhs of arrow: {arrow_rhs:?}"))
                        };
                        self.emit(Button::Replace(replace_from, replace_to));
                    } else {
                        self.emit(Button::Append(n));
                    }
                }
                Token::Asterisk => {
                    let asterisk_arg = self.consume();
                    let Token::Number(n) = asterisk_arg else {
                        self.error(&format!("invalid token after asterisk: {asterisk_arg:?}"));
                    };
                    self.emit(Button::Multiply(n));
                }
                Token::Slash => {
                    let slash_arg = self.consume();
                    let Token::Number(n) = slash_arg else {
                        self.error(&format!("invalid token after slash: {slash_arg:?}"));
                    };
                    self.emit(Button::Divide(n));
                }
                Token::Oct => {
                    self.emit(Button::Octalify);
                }
                Token::Bksp => {
                    self.emit(Button::Backspace);
                }
                _ => self.error(&format!(
                    "button command can't start with: {button_start_token:?}"
                )),
            }
            self.consume_only(Token::BracketClose);
        }

        // --

        fn error(&self, msg: &str) -> ! {
            panic!("parse error: {msg}")
        }
        fn consume(&mut self) -> Token {
            let next_token = self
                .peek(0)
                .unwrap_or_else(|| self.error("nothing to consume"));
            self.cursor += 1;
            next_token
        }
        fn peek(&self, n: usize) -> Option<Token> {
            self.tokens.get(self.cursor + n).cloned()
        }
        fn emit(&mut self, b: Button) {
            self.buttons.push(b);
        }

        // --

        fn consume_only(&mut self, t: Token) {
            let next_token = self.consume();
            if next_token != t {
                self.error(&format!("wanted {t:?}, got {next_token:?}"));
            }
        }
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
        Eof,
    }
}
