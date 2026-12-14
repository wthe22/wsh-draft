use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum TokenType {
    Comment,
    Whitespace,
    Newline,
    Number,
    String,
    Substitution,
    FStringStart,
    FStringPart,
    FStringEnd,
    OpenOp,
    CloseOp,
    Op,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Clone, Debug)]
pub struct Token {
    pub ttype: TokenType,
    pub value: String,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:12} {:?}", format!("{}", self.ttype), self.value)
    }
}

struct SourceIter {
    source: Vec<char>,
    position: usize,
}

impl SourceIter {
    pub fn new(source: String) -> Self {
        SourceIter {
            source: source.chars().collect(),
            position: 0,
        }
    }

    pub fn find(&self, offset: usize, patterns: &[&str]) -> Option<(usize, String)> {
        let patterns_char: Vec<Vec<char>> = patterns.iter().map(|p| p.chars().collect()).collect();
        let mut start = self.position + offset;
        while start < self.source.len() {
            for i in 0..patterns.len() {
                if self.source.get(start..start + patterns_char[i].len())? == patterns_char[i] {
                    return Some((start - self.position, patterns[i].to_string()));
                }
            }
            start += 1;
        }
        None
    }

    pub fn remaining_count(&mut self) -> usize {
        self.source.len() - self.position
    }

    pub fn peek(&self, offset: usize, count: usize) -> Option<String> {
        let start = self.position + offset;
        self.source
            .get(start..start + count)
            .map(|s| s.iter().collect())
    }

    pub fn next(&mut self, count: usize) -> Option<String> {
        let start = self.position;
        self.position += count;
        self.source
            .get(start..start + count)
            .map(|s| s.iter().collect())
    }

    pub fn has_next(&self, offset: usize) -> bool {
        self.position + offset < self.source.len()
    }
}

pub fn tokenize(source: String) -> Result<Vec<Token>, String> {
    let mut src = SourceIter::new(source);
    match capture_all(&mut src) {
        Ok(tokens) => Ok(tokens),
        Err(err) => Err(format!("{} at offset {}", err, src.position)),
    }
}

fn capture_all(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    let mut tokens: Vec<Token> = vec![];
    let mut maybe_number = true;
    let mut maybe_newline = true;
    while let Some(c) = src.peek(0, 1).as_deref() {
        let mut result: Vec<Token> = match c {
            "#" => capture_comment(src)?,
            "\r" | "\n" if maybe_newline => match capture_newline(src) {
                Ok(nl) => nl,
                Err(_) => {
                    maybe_newline = false;
                    continue;
                }
            },
            " " | "\t" | "\r" => capture_whitespace(src)?,
            "{" | "[" | "(" => capture_one(src, TokenType::OpenOp)?,
            "}" | "]" | ")" => capture_one(src, TokenType::CloseOp)?,
            "$" => capture_substitution(src)?,
            "." | "," | ":" | ";" | "\\" => capture_one(src, TokenType::Op)?,
            "\"" => capture_doublequote_string(src)?,
            "'" => capture_singleqoute_string(src)?,
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" if maybe_number => {
                match capture_number(src) {
                    Ok(num) => num,
                    Err(_) => {
                        maybe_number = false;
                        continue;
                    }
                }
            }
            _ => {
                let consume = match src.find(
                    1,
                    &[
                        "#", " ", "\t", "\r", "\n", "{", "[", "(", "}", "]", ")", "$", ".", ",",
                        ":", ";", "\"",
                    ],
                ) {
                    Some((n, _)) => n,
                    None => src.remaining_count(),
                };
                let value = src.next(consume).ok_or_else(|| {
                    "Unexpected end of input while reading unquoted string".to_string()
                })?;
                let token = Token {
                    ttype: TokenType::String,
                    value,
                };
                vec![token]
            }
        };
        tokens.append(&mut result);
        maybe_number = true;
        maybe_newline = true;
    }
    Ok(tokens)
}

fn capture_one(src: &mut SourceIter, tt: TokenType) -> Result<Vec<Token>, String> {
    let value = src.next(1).ok_or_else(|| {
        "Unexpected end of input while reading single character token".to_string()
    })?;
    let token = Token { ttype: tt, value };
    Ok(vec![token])
}

fn capture_comment(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with a #
    let consume = src
        .find(1, &["\n", "\r\n"])
        .map(|(n, _)| n)
        .unwrap_or_else(|| src.remaining_count());

    let value = src
        .next(consume)
        .ok_or_else(|| "Unexpected end of input while reading comment".to_string())?;
    let token = Token {
        ttype: TokenType::Comment,
        value,
    };
    Ok(vec![token])
}

fn capture_newline(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    if src.peek(0, 2).as_deref() == Some("\r\n") {
        let value = src
            .next(2)
            .ok_or_else(|| "Unexpected end of input while reading CRLF newline".to_string())?;
        let token = Token {
            ttype: TokenType::Newline,
            value,
        };
        return Ok(vec![token]);
    }
    if src.peek(0, 1).as_deref() == Some("\n") {
        let value = src
            .next(1)
            .ok_or_else(|| "Unexpected end of input while reading newline".to_string())?;
        let token = Token {
            ttype: TokenType::Newline,
            value,
        };
        return Ok(vec![token]);
    }
    Err("Expected newline character (\\n or \\r\\n)".to_string())
}

fn capture_whitespace(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with a whitespace
    let mut consume = 1;
    while let Some(c) = src.peek(consume, 1).as_deref() {
        match c {
            " " | "\t" => (),
            "\r" => {
                if src.peek(consume, 2).as_deref() == Some("\r\n") {
                    break;
                }
            }
            _ => break,
        };
        consume += 1;
    }
    let value = src
        .next(consume)
        .ok_or_else(|| "Unexpected end of input while reading whitespace".to_string())?;
    let token = Token {
        ttype: TokenType::Whitespace,
        value,
    };
    Ok(vec![token])
}

fn capture_number(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with 0-9
    let mut consume = 1;
    let mut has_dot = false;
    while let Some(c) = src.peek(consume, 1).as_deref() {
        match c {
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => (),
            "." => {
                if has_dot {
                    return Err("Invalid number: multiple decimal points".to_string());
                }
                has_dot = true;
            }
            "_" => (),
            _ => break,
        }
        consume += 1
    }
    if src.peek(consume - 1, 1).as_deref() == Some("_") {
        return Err("Invalid number: cannot end with underscore".to_string());
    }
    let value = src
        .next(consume)
        .ok_or_else(|| "Unexpected end of input while reading number".to_string())?;
    let token = Token {
        ttype: TokenType::Number,
        value,
    };
    Ok(vec![token])
}

fn capture_doublequote_string(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with "
    let mut consume = 1;
    loop {
        let c = src
            .peek(consume, 1)
            .ok_or_else(|| "Unterminated double-quoted string: missing closing '\"'".to_string())?;
        consume += 1;
        match c.as_str() {
            "\"" => break,
            "\\" => {
                if !src.has_next(consume + 1) {
                    return Err("Unterminated escape sequence in double-quoted string".to_string());
                }
                consume += 1;
            }
            _ => (),
        }
    }
    let value = src
        .next(consume)
        .ok_or_else(|| "Unexpected end of input while reading double-quoted string".to_string())?;
    let token = Token {
        ttype: TokenType::String,
        value,
    };
    Ok(vec![token])
}

fn capture_singleqoute_string(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with '
    let (consume, _) = src
        .find(1, &["'"])
        .ok_or_else(|| "Unterminated single-quoted string: missing closing '\\''".to_string())?;
    let value = src
        .next(consume + 1)
        .ok_or_else(|| "Unexpected end of input while reading single-quoted string".to_string())?;
    let token = Token {
        ttype: TokenType::String,
        value,
    };
    Ok(vec![token])
}

fn capture_substitution(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with $
    let consume = if src.peek(0, 3).as_deref() == Some("$..") {
        3
    } else {
        1
    };
    let value = src
        .next(consume)
        .ok_or_else(|| "Unexpected end of input while reading substitution operator".to_string())?;
    let mut tokens = vec![Token {
        ttype: TokenType::Substitution,
        value,
    }];
    match src.peek(0, 1).as_deref() {
        Some("\"") => {
            let mut result = capture_fstring(src)?;
            tokens.append(&mut result);
        }
        Some("{") => {
            let mut result = capture_variable(src)?;
            tokens.append(&mut result);
        }
        Some("(") => {
            let mut result = capture_command(src)?;
            tokens.append(&mut result);
        }
        Some("[") => {
            let mut result = capture_math(src)?;
            tokens.append(&mut result);
        }
        Some(c) => {
            return Err(format!(
                "Expected '\"' after substitution operator '$', found '{}'",
                c
            ));
        }
        None => return Err("Unexpected end of input after substitution operator '$'".to_string()),
    };
    Ok(tokens)
}

fn capture_fstring(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with "
    let start_value = src
        .next(1)
        .ok_or_else(|| "Unexpected end of input at f-string start".to_string())?;
    let mut tokens = vec![Token {
        ttype: TokenType::FStringStart,
        value: start_value,
    }];
    let mut maybe_variable = true;
    loop {
        let c = src
            .peek(0, 1)
            .ok_or_else(|| "Unterminated f-string: missing closing '\"'".to_string())?;
        match c.as_str() {
            "\"" => {
                let end_value = src
                    .next(1)
                    .ok_or_else(|| "Unexpected end of input at f-string end".to_string())?;
                tokens.push(Token {
                    ttype: TokenType::FStringEnd,
                    value: end_value,
                });
                break;
            }
            "{" if maybe_variable => match src.peek(0, 2).as_deref() {
                Some("{{") => {
                    maybe_variable = false;
                    continue;
                }
                _ => {
                    let mut t = capture_variable(src)?;
                    tokens.append(&mut t);
                }
            },
            _ => {
                let mut t = capture_fstring_part(src)?;
                tokens.append(&mut t);
            }
        }
        maybe_variable = true;
    }
    Ok(tokens)
}

fn capture_fstring_part(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    let mut consume = 0;
    loop {
        let Some(c) = src.peek(consume, 1) else {
            break;
        };
        match c.as_str() {
            "\"" => break,
            "\\" => {
                if !src.has_next(consume + 1) {
                    return Err("Unterminated escape sequence in f-string".to_string());
                }
                consume += 2;
            }
            "{" => {
                if src.peek(consume + 1, 1).as_deref() == Some("{") {
                    consume += 2;
                } else {
                    break;
                }
            }
            _ => consume += 1,
        }
    }
    let value = src
        .next(consume)
        .ok_or_else(|| "Unexpected end of input while reading f-string part".to_string())?;
    let token = Token {
        ttype: TokenType::FStringPart,
        value,
    };
    Ok(vec![token])
}

fn capture_variable(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with { not {{
    let open_value = src
        .next(1)
        .ok_or_else(|| "Unexpected end of input at variable start".to_string())?;
    let mut tokens = vec![Token {
        ttype: TokenType::OpenOp,
        value: open_value,
    }];
    while let Some(c) = src.peek(0, 1).as_deref() {
        let mut result: Vec<Token> = match c {
            "." => capture_one(src, TokenType::Op)?,
            "}" => {
                let close_value = src
                    .next(1)
                    .ok_or_else(|| "Unexpected end of input at variable end".to_string())?;
                tokens.push(Token {
                    ttype: TokenType::CloseOp,
                    value: close_value,
                });
                break;
            }
            "{" => capture_variable(src)?,
            _ => capture_variable_unquoted_string(src)?,
        };
        tokens.append(&mut result);
    }
    Ok(tokens)
}

fn capture_variable_unquoted_string(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    let consume = match src.find(
        1,
        &[
            "#", " ", "\t", "\r", "\n", "{", "[", "(", "}", "]", ")", "$", ".", ",", ":", ";", "\"",
        ],
    ) {
        Some((n, _)) => n,
        None => src.remaining_count(),
    };
    let value = src
        .next(consume)
        .ok_or_else(|| "Unexpected end of input while reading variable name".to_string())?;
    if value.is_empty() {
        return Err("Expected non-empty variable name".to_string());
    }
    let token = Token {
        ttype: TokenType::String,
        value,
    };
    Ok(vec![token])
}

fn capture_command(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with (
    let start_value = src.next(1).ok_or_else(|| {
        "Unexpected end of input while reading command substitution operator".to_string()
    })?;
    let mut tokens = vec![Token {
        ttype: TokenType::OpenOp,
        value: start_value,
    }];
    let mut maybe_number = true;
    let mut maybe_newline = true;
    loop {
        let c = src
            .peek(0, 1)
            .ok_or_else(|| "Unterminated command block: missing closing ')'")?;
        let mut result: Vec<Token> = match c.as_str() {
            "#" => capture_comment(src)?,
            "\r" | "\n" if maybe_newline => match capture_newline(src) {
                Ok(nl) => nl,
                Err(_) => {
                    maybe_newline = false;
                    continue;
                }
            },
            " " | "\t" | "\r" => capture_whitespace(src)?,
            "(" => capture_one(src, TokenType::OpenOp)?,
            ")" => {
                let close_value = src
                    .next(1)
                    .ok_or_else(|| "Unexpected end of input at command block".to_string())?;
                tokens.push(Token {
                    ttype: TokenType::CloseOp,
                    value: close_value,
                });
                break;
            }
            "{" => capture_one(src, TokenType::OpenOp)?,
            "}" => capture_one(src, TokenType::CloseOp)?,
            "[" => capture_one(src, TokenType::OpenOp)?,
            "]" => capture_one(src, TokenType::CloseOp)?,
            "$" => capture_substitution(src)?,
            "\"" => capture_doublequote_string(src)?,
            "'" => capture_singleqoute_string(src)?,
            "." | "," | ":" | ";" | "\\" => capture_one(src, TokenType::Op)?,
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" if maybe_number => {
                match capture_number(src) {
                    Ok(num) => num,
                    Err(_) => {
                        maybe_number = false;
                        continue;
                    }
                }
            }
            _ => {
                let consume = match src.find(
                    1,
                    &[
                        "#", " ", "\t", "\r", "\n", "{", "[", "(", "}", "]", ")", "$", ".", ",",
                        ":", ";", "\"", "'",
                    ],
                ) {
                    Some((n, _)) => n,
                    None => src.remaining_count(),
                };
                let value = src.next(consume).ok_or_else(|| {
                    "Unexpected end of input while reading command token".to_string()
                })?;
                let token = Token {
                    ttype: TokenType::String,
                    value,
                };
                vec![token]
            }
        };
        tokens.append(&mut result);
        maybe_number = true;
        maybe_newline = true;
    }
    Ok(tokens)
}

fn capture_math(src: &mut SourceIter) -> Result<Vec<Token>, String> {
    // Assume string starts with [
    let start_value = src.next(1).ok_or_else(|| {
        "Unexpected end of input while reading math substitution operator".to_string()
    })?;
    let mut tokens = vec![Token {
        ttype: TokenType::OpenOp,
        value: start_value,
    }];
    let mut maybe_number = true;
    let mut maybe_newline = true;
    loop {
        let c = src
            .peek(0, 1)
            .ok_or_else(|| "Unterminated math block: missing closing ']'")?;
        let mut result: Vec<Token> = match c.as_str() {
            "#" => capture_comment(src)?,
            "\r" | "\n" if maybe_newline => match capture_newline(src) {
                Ok(nl) => nl,
                Err(_) => {
                    maybe_newline = false;
                    continue;
                }
            },
            " " | "\t" | "\r" => capture_whitespace(src)?,
            "(" => capture_one(src, TokenType::OpenOp)?,
            ")" => capture_one(src, TokenType::CloseOp)?,
            "{" => capture_variable(src)?,
            "$" => capture_substitution(src)?,
            "]" => {
                let end_value = src
                    .next(1)
                    .ok_or_else(|| "Unexpected end of input at math block".to_string())?;
                tokens.push(Token {
                    ttype: TokenType::CloseOp,
                    value: end_value,
                });
                break;
            }
            "+" | "-" | "*" | "/" | "%" | "^" => capture_one(src, TokenType::Op)?,
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" if maybe_number => {
                match capture_number(src) {
                    Ok(num) => num,
                    Err(_) => {
                        maybe_number = false;
                        continue;
                    }
                }
            }
            _ => {
                return Err(format!("Expected math token, found '{}'", c));
            }
        };
        tokens.append(&mut result);
    }
    Ok(tokens)
}
