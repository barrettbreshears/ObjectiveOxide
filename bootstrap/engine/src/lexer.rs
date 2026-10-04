#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    String(String),
    Number(i64),
    Import,
    Fn,
    Class,
    Protocol,
    Var,
    Init,
    Msg,
    Let,
    Try,
    If,
    Else,
    While,
    Return,
    True,
    False,
    Mut,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Colon,
    Semicolon,
    Comma,
    Dot,
    Amp,
    Eq,
    Less,
    Greater,
    Arrow,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let mut lexer = Lexer {
        chars: source.chars().collect(),
        index: 0,
        line: 1,
        column: 1,
    };
    lexer.lex()
}

struct Lexer {
    chars: Vec<char>,
    index: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    fn lex(&mut self) -> Result<Vec<Token>, LexError> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.peek() {
            match ch {
                ' ' | '\r' | '\t' => {
                    self.advance();
                }
                '\n' => {
                    self.advance_newline();
                }
                '/' if self.peek_next() == Some('/') => {
                    self.skip_line_comment();
                }
                '"' => tokens.push(self.string()?),
                '-' if self.peek_next() == Some('>') => tokens.push(self.arrow()),
                ch if ch.is_ascii_digit() => tokens.push(self.number()?),
                '(' => tokens.push(self.single(TokenKind::LParen)),
                ')' => tokens.push(self.single(TokenKind::RParen)),
                '{' => tokens.push(self.single(TokenKind::LBrace)),
                '}' => tokens.push(self.single(TokenKind::RBrace)),
                '[' => tokens.push(self.single(TokenKind::LBracket)),
                ']' => tokens.push(self.single(TokenKind::RBracket)),
                ':' => tokens.push(self.single(TokenKind::Colon)),
                ';' => tokens.push(self.single(TokenKind::Semicolon)),
                ',' => tokens.push(self.single(TokenKind::Comma)),
                '.' => tokens.push(self.single(TokenKind::Dot)),
                '&' => tokens.push(self.single(TokenKind::Amp)),
                '=' => tokens.push(self.single(TokenKind::Eq)),
                '<' => tokens.push(self.single(TokenKind::Less)),
                '>' => tokens.push(self.single(TokenKind::Greater)),
                ch if is_ident_start(ch) => tokens.push(self.ident()),
                other => {
                    return Err(LexError {
                        message: format!("unexpected character `{other}`"),
                        line: self.line,
                        column: self.column,
                    });
                }
            }
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            line: self.line,
            column: self.column,
        });

        Ok(tokens)
    }

    fn single(&mut self, kind: TokenKind) -> Token {
        let token = Token {
            kind,
            line: self.line,
            column: self.column,
        };
        self.advance();
        token
    }

    fn ident(&mut self) -> Token {
        let line = self.line;
        let column = self.column;
        let start = self.index;

        while matches!(self.peek(), Some(ch) if is_ident_continue(ch)) {
            self.advance();
        }

        let text: String = self.chars[start..self.index].iter().collect();
        let kind = match text.as_str() {
            "import" => TokenKind::Import,
            "fn" => TokenKind::Fn,
            "class" => TokenKind::Class,
            "protocol" => TokenKind::Protocol,
            "var" => TokenKind::Var,
            "init" => TokenKind::Init,
            "msg" => TokenKind::Msg,
            "let" => TokenKind::Let,
            "try" => TokenKind::Try,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "return" => TokenKind::Return,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "mut" => TokenKind::Mut,
            _ => TokenKind::Ident(text),
        };

        Token { kind, line, column }
    }

    fn number(&mut self) -> Result<Token, LexError> {
        let line = self.line;
        let column = self.column;
        let start = self.index;

        while matches!(self.peek(), Some(ch) if ch.is_ascii_digit()) {
            self.advance();
        }

        let text: String = self.chars[start..self.index].iter().collect();
        let value = text.parse::<i64>().map_err(|_| LexError {
            message: format!("invalid integer literal `{text}`"),
            line,
            column,
        })?;

        Ok(Token {
            kind: TokenKind::Number(value),
            line,
            column,
        })
    }

    fn arrow(&mut self) -> Token {
        let token = Token {
            kind: TokenKind::Arrow,
            line: self.line,
            column: self.column,
        };
        self.advance();
        self.advance();
        token
    }

    fn string(&mut self) -> Result<Token, LexError> {
        let line = self.line;
        let column = self.column;
        self.advance();
        let mut value = String::new();

        while let Some(ch) = self.peek() {
            match ch {
                '"' => {
                    self.advance();
                    return Ok(Token {
                        kind: TokenKind::String(value),
                        line,
                        column,
                    });
                }
                '\n' => {
                    return Err(LexError {
                        message: "unterminated string literal".to_string(),
                        line,
                        column,
                    });
                }
                '\\' => {
                    self.advance();
                    let escaped = self.peek().ok_or_else(|| LexError {
                        message: "unterminated string escape".to_string(),
                        line,
                        column,
                    })?;
                    value.push(match escaped {
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        '"' => '"',
                        '\\' => '\\',
                        other => other,
                    });
                    self.advance();
                }
                other => {
                    value.push(other);
                    self.advance();
                }
            }
        }

        Err(LexError {
            message: "unterminated string literal".to_string(),
            line,
            column,
        })
    }

    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == '\n' {
                break;
            }
            self.advance();
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.index + 1).copied()
    }

    fn advance(&mut self) {
        self.index += 1;
        self.column += 1;
    }

    fn advance_newline(&mut self) {
        self.index += 1;
        self.line += 1;
        self.column = 1;
    }
}

fn is_ident_start(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphabetic()
}

fn is_ident_continue(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carriage_return_escape_is_preserved_with_existing_escapes() {
        let tokens = lex(r#""\r\n\t\"\\""#).unwrap();
        assert_eq!(tokens[0].kind, TokenKind::String("\r\n\t\"\\".into()));
        assert_eq!(tokens[0].line, 1);
    }
}
