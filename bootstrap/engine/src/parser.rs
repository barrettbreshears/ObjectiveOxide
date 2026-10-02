use crate::ast::*;
use crate::lexer::{LexError, Token, TokenKind, lex};

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl From<LexError> for ParseError {
    fn from(error: LexError) -> Self {
        Self {
            message: error.message,
            line: error.line,
            column: error.column,
        }
    }
}

pub struct Parser {
    tokens: Vec<Token>,
    index: usize,
}

impl Parser {
    pub fn new(source: &str) -> Result<Self, ParseError> {
        Ok(Self {
            tokens: lex(source)?,
            index: 0,
        })
    }

    pub fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut items = Vec::new();

        while !self.at(&TokenKind::Eof) {
            items.push(match self.peek_kind() {
                TokenKind::Import => Item::Import(self.parse_import()?),
                TokenKind::Fn => Item::Function(self.parse_function()?),
                TokenKind::Class => Item::Class(self.parse_class()?),
                TokenKind::Protocol => Item::Protocol(self.parse_protocol()?),
                _ => return Err(self.error("expected `import`, `fn`, `class`, or `protocol`")),
            });
        }

        Ok(Program { items })
    }

    fn parse_import(&mut self) -> Result<Import, ParseError> {
        self.expect(TokenKind::Import, "expected `import`")?;
        let path = match self.peek_kind() {
            TokenKind::String(path) => path.clone(),
            _ => return Err(self.error("expected import path string")),
        };
        self.advance();
        self.expect(TokenKind::Semicolon, "expected `;`")?;
        Ok(Import { path })
    }

    fn parse_function(&mut self) -> Result<Function, ParseError> {
        self.expect(TokenKind::Fn, "expected `fn`")?;
        let name = self.expect_ident("expected function name")?;
        self.expect(TokenKind::LParen, "expected `(`")?;
        let params = self.parse_param_list(TokenKind::RParen)?;
        self.expect(TokenKind::RParen, "expected `)`")?;
        let return_type = if self.match_kind(&TokenKind::Arrow) {
            Some(self.parse_type()?)
        } else {
            None
        };
        let body = self.parse_block()?;

        Ok(Function {
            name,
            params,
            return_type,
            body,
        })
    }

    fn parse_class(&mut self) -> Result<Class, ParseError> {
        self.expect(TokenKind::Class, "expected `class`")?;
        let name = self.expect_ident("expected class name")?;
        let mut conforms_to = Vec::new();
        if self.match_kind(&TokenKind::Colon) {
            loop {
                conforms_to.push(self.expect_ident("expected protocol name")?);
                if !self.match_kind(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenKind::LBrace, "expected `{`")?;
        let mut members = Vec::new();

        while !self.at(&TokenKind::RBrace) {
            members.push(match self.peek_kind() {
                TokenKind::Var => ClassMember::Field(self.parse_field()?),
                TokenKind::Init => ClassMember::Init(self.parse_init()?),
                TokenKind::Msg => ClassMember::Message(self.parse_message_method()?),
                _ => return Err(self.error("expected class member")),
            });
        }

        self.expect(TokenKind::RBrace, "expected `}`")?;
        Ok(Class {
            name,
            conforms_to,
            members,
        })
    }

    fn parse_protocol(&mut self) -> Result<Protocol, ParseError> {
        self.expect(TokenKind::Protocol, "expected `protocol`")?;
        let name = self.expect_ident("expected protocol name")?;
        self.expect(TokenKind::LBrace, "expected `{`")?;
        let mut requirements = Vec::new();

        while !self.at(&TokenKind::RBrace) {
            match self.peek_kind() {
                TokenKind::Msg => {
                    self.advance();
                    let selector = self.parse_method_selector()?;
                    self.expect(TokenKind::Semicolon, "expected `;`")?;
                    requirements.push(ProtocolRequirement::Message(selector));
                }
                _ => return Err(self.error("expected protocol requirement")),
            }
        }

        self.expect(TokenKind::RBrace, "expected `}`")?;
        Ok(Protocol { name, requirements })
    }

    fn parse_field(&mut self) -> Result<Field, ParseError> {
        self.expect(TokenKind::Var, "expected `var`")?;
        let name = self.expect_ident("expected field name")?;
        self.expect(TokenKind::Colon, "expected `:`")?;
        let ty = self.parse_type()?;
        let default = if self.match_kind(&TokenKind::Eq) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        self.expect(TokenKind::Semicolon, "expected `;`")?;

        Ok(Field { name, ty, default })
    }

    fn parse_init(&mut self) -> Result<Init, ParseError> {
        self.expect(TokenKind::Init, "expected `init`")?;
        let params = self.parse_keyword_params_until_block()?;
        let body = self.parse_block()?;
        Ok(Init { params, body })
    }

    fn parse_message_method(&mut self) -> Result<MessageMethod, ParseError> {
        self.expect(TokenKind::Msg, "expected `msg`")?;
        let selector = self.parse_method_selector()?;
        let return_type = if self.match_kind(&TokenKind::Arrow) {
            Some(self.parse_type()?)
        } else {
            None
        };
        let body = self.parse_block()?;
        Ok(MessageMethod {
            selector,
            return_type,
            body,
        })
    }

    fn parse_param_list(&mut self, terminator: TokenKind) -> Result<Vec<Param>, ParseError> {
        let mut params = Vec::new();
        if self.at(&terminator) {
            return Ok(params);
        }

        loop {
            params.push(self.parse_param()?);
            if !self.match_kind(&TokenKind::Comma) {
                break;
            }
        }

        Ok(params)
    }

    fn parse_keyword_params_until_block(&mut self) -> Result<Vec<Param>, ParseError> {
        let mut params = Vec::new();
        while !self.at(&TokenKind::LBrace) {
            params.push(self.parse_param()?);
            if !self.match_kind(&TokenKind::Comma) && !self.at(&TokenKind::LBrace) {
                continue;
            }
        }
        Ok(params)
    }

    fn parse_param(&mut self) -> Result<Param, ParseError> {
        let first = self.expect_ident("expected parameter name")?;
        let (external_label, name) = if self.peek_is_ident() && !self.at_next(&TokenKind::Colon) {
            (Some(first), self.expect_ident("expected parameter name")?)
        } else {
            (None, first)
        };
        self.expect(TokenKind::Colon, "expected `:`")?;
        let ty = self.parse_type()?;

        Ok(Param {
            external_label,
            name,
            ty,
        })
    }

    fn parse_type(&mut self) -> Result<TypeRef, ParseError> {
        let mut immutable_borrow = false;
        let mut mutable_borrow = false;

        if self.match_kind(&TokenKind::Amp) {
            if self.match_kind(&TokenKind::Mut) {
                mutable_borrow = true;
            } else {
                immutable_borrow = true;
            }
        }

        let name = self.expect_ident("expected type name")?;
        let mut args = Vec::new();
        if self.match_kind(&TokenKind::Less) {
            loop {
                args.push(self.parse_type()?);
                if !self.match_kind(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(TokenKind::Greater, "expected `>`")?;
        }
        Ok(TypeRef {
            name,
            args,
            immutable_borrow,
            mutable_borrow,
        })
    }

    fn parse_method_selector(&mut self) -> Result<MethodSelector, ParseError> {
        let first = self.expect_ident("expected message selector")?;

        if self.peek_is_ident() && self.at_next(&TokenKind::Colon) {
            let name = self.expect_ident("expected message parameter name")?;
            self.expect(TokenKind::Colon, "expected `:`")?;
            let ty = self.parse_type()?;
            let mut pieces = vec![MethodSelectorPiece {
                label: first,
                parameter: Some(Param {
                    external_label: None,
                    name,
                    ty,
                }),
            }];

            while self.peek_is_ident() && !self.at_next(&TokenKind::LBrace) {
                let label = self.expect_ident("expected message selector")?;
                let (name, ty) = if self.match_kind(&TokenKind::Colon) {
                    ("value".to_string(), self.parse_type()?)
                } else {
                    let name = self.expect_ident("expected message parameter name")?;
                    self.expect(TokenKind::Colon, "expected `:`")?;
                    (name, self.parse_type()?)
                };
                pieces.push(MethodSelectorPiece {
                    label,
                    parameter: Some(Param {
                        external_label: None,
                        name,
                        ty,
                    }),
                });
            }

            return Ok(MethodSelector { pieces });
        }

        if self.match_kind(&TokenKind::Colon) {
            let ty = self.parse_type()?;
            return Ok(MethodSelector {
                pieces: vec![MethodSelectorPiece {
                    label: first,
                    parameter: Some(Param {
                        external_label: None,
                        name: "value".to_string(),
                        ty,
                    }),
                }],
            });
        }

        Ok(MethodSelector {
            pieces: vec![MethodSelectorPiece {
                label: first,
                parameter: None,
            }],
        })
    }

    fn parse_block(&mut self) -> Result<Block, ParseError> {
        self.expect(TokenKind::LBrace, "expected `{`")?;
        let mut statements = Vec::new();

        while !self.at(&TokenKind::RBrace) {
            statements.push(self.parse_stmt()?);
        }

        self.expect(TokenKind::RBrace, "expected `}`")?;
        Ok(Block { statements })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        if self.match_kind(&TokenKind::Let) {
            let name = self.expect_ident("expected binding name")?;
            self.expect(TokenKind::Eq, "expected `=`")?;
            let propagates_error = self.match_kind(&TokenKind::Try);
            let value = self.parse_expr()?;
            self.expect(TokenKind::Semicolon, "expected `;`")?;
            return Ok(if propagates_error {
                Stmt::TryLet { name, value }
            } else {
                Stmt::Let { name, value }
            });
        }

        if self.match_kind(&TokenKind::If) {
            let condition = self.parse_expr()?;
            let then_block = self.parse_block()?;
            let else_block = if self.match_kind(&TokenKind::Else) {
                Some(self.parse_block()?)
            } else {
                None
            };
            return Ok(Stmt::If {
                condition,
                then_block,
                else_block,
            });
        }

        if self.match_kind(&TokenKind::While) {
            let condition = self.parse_expr()?;
            let body = self.parse_block()?;
            return Ok(Stmt::While { condition, body });
        }

        if self.match_kind(&TokenKind::Return) {
            if self.match_kind(&TokenKind::Semicolon) {
                return Ok(Stmt::Return(None));
            }
            let value = self.parse_expr()?;
            self.expect(TokenKind::Semicolon, "expected `;`")?;
            return Ok(Stmt::Return(Some(value)));
        }

        let expr = self.parse_expr()?;
        if self.match_kind(&TokenKind::Eq) {
            let value = self.parse_expr()?;
            self.expect(TokenKind::Semicolon, "expected `;`")?;
            return Ok(Stmt::Assign {
                target: expr,
                value,
            });
        }

        self.expect(TokenKind::Semicolon, "expected `;`")?;
        Ok(Stmt::Expr(expr))
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        match self.peek_kind() {
            TokenKind::String(value) => {
                let value = value.clone();
                self.advance();
                Ok(Expr::String(value))
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr::Bool(true))
            }
            TokenKind::Number(value) => {
                let value = *value;
                self.advance();
                Ok(Expr::Number(value))
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr::Bool(false))
            }
            TokenKind::LBracket => self.parse_message_send(),
            TokenKind::Ident(_) => self.parse_ident_expr(true),
            _ => Err(self.error("expected expression")),
        }
    }

    fn parse_ident_expr(&mut self, allow_keyword_construct: bool) -> Result<Expr, ParseError> {
        let name = self.expect_ident("expected identifier")?;

        if allow_keyword_construct && (self.at(&TokenKind::Colon) || self.peek_is_keyword_piece()) {
            return self.parse_keyword_construct(name);
        }

        let mut expr = Expr::Ident(name);

        while self.match_kind(&TokenKind::Dot) {
            let field = self.expect_ident("expected member name")?;
            expr = Expr::Member {
                base: Box::new(expr),
                field,
            };
        }

        if self.match_kind(&TokenKind::LParen) {
            let mut args = Vec::new();
            if !self.at(&TokenKind::RParen) {
                loop {
                    args.push(self.parse_expr()?);
                    if !self.match_kind(&TokenKind::Comma) {
                        break;
                    }
                }
            }
            self.expect(TokenKind::RParen, "expected `)`")?;
            expr = Expr::Call {
                callee: Box::new(expr),
                args,
            };
        }

        Ok(expr)
    }

    fn parse_keyword_construct(&mut self, callee: String) -> Result<Expr, ParseError> {
        let selector = self.parse_keyword_selector()?;
        Ok(Expr::KeywordConstruct { callee, selector })
    }

    fn parse_message_send(&mut self) -> Result<Expr, ParseError> {
        self.expect(TokenKind::LBracket, "expected `[`")?;
        let receiver = match self.peek_kind() {
            TokenKind::Ident(_) => self.parse_ident_expr(false)?,
            TokenKind::LBracket => self.parse_message_send()?,
            _ => return Err(self.error("expected message receiver")),
        };
        let selector = self.parse_keyword_selector()?;
        self.expect(TokenKind::RBracket, "expected `]`")?;
        Ok(Expr::MessageSend {
            receiver: Box::new(receiver),
            selector,
        })
    }

    fn parse_keyword_selector(&mut self) -> Result<Selector, ParseError> {
        let mut pieces = Vec::new();
        let first = self.expect_ident("expected selector")?;

        if self.match_kind(&TokenKind::Colon) {
            let argument = self.parse_selector_argument()?;
            pieces.push(SelectorPiece {
                label: first,
                argument: Some(argument),
            });

            while self.peek_is_keyword_piece() {
                let label = self.expect_ident("expected selector piece")?;
                self.expect(TokenKind::Colon, "expected `:`")?;
                let argument = self.parse_selector_argument()?;
                pieces.push(SelectorPiece {
                    label,
                    argument: Some(argument),
                });
            }
        } else {
            pieces.push(SelectorPiece {
                label: first,
                argument: None,
            });
        }

        Ok(Selector { pieces })
    }

    fn parse_selector_argument(&mut self) -> Result<Expr, ParseError> {
        match self.peek_kind() {
            TokenKind::Ident(_) => self.parse_ident_expr(false),
            _ => self.parse_expr(),
        }
    }

    fn peek_is_keyword_piece(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Ident(_)) && self.at_next(&TokenKind::Colon)
    }

    fn expect_ident(&mut self, message: &str) -> Result<String, ParseError> {
        match self.peek_kind() {
            TokenKind::Ident(value) => {
                let value = value.clone();
                self.advance();
                Ok(value)
            }
            _ => Err(self.error(message)),
        }
    }

    fn expect(&mut self, kind: TokenKind, message: &str) -> Result<(), ParseError> {
        if self.at(&kind) {
            self.advance();
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn match_kind(&mut self, kind: &TokenKind) -> bool {
        if self.at(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn at(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(self.peek_kind()) == std::mem::discriminant(kind)
    }

    fn at_next(&self, kind: &TokenKind) -> bool {
        self.tokens.get(self.index + 1).is_some_and(|token| {
            std::mem::discriminant(&token.kind) == std::mem::discriminant(kind)
        })
    }

    fn peek_is_ident(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Ident(_))
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.tokens[self.index].kind
    }

    fn advance(&mut self) {
        self.index += 1;
    }

    fn error(&self, message: &str) -> ParseError {
        let token = &self.tokens[self.index];
        ParseError {
            message: message.to_string(),
            line: token.line,
            column: token.column,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hello_example() {
        let source = include_str!("../../../examples/hello.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        assert_eq!(program.items.len(), 1);
    }

    #[test]
    fn parses_import_declaration() {
        let mut parser = Parser::new("import \"shared.oox\";\nfn main() {}\n").unwrap();
        let program = parser.parse_program().unwrap();

        assert_eq!(program.items.len(), 2);
        assert!(matches!(
            &program.items[0],
            Item::Import(import) if import.path == "shared.oox"
        ));
    }

    #[test]
    fn parses_messaging_example() {
        let source = include_str!("../../../examples/messaging.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        assert_eq!(program.items.len(), 2);
    }

    #[test]
    fn parses_message_return_type() {
        let mut parser =
            Parser::new("class Scanner { msg scan source: String -> String { return source; } }")
                .unwrap();
        let program = parser.parse_program().unwrap();
        let Item::Class(class) = &program.items[0] else {
            panic!("expected class");
        };
        let ClassMember::Message(method) = &class.members[0] else {
            panic!("expected message");
        };
        assert_eq!(
            method.return_type.as_ref().map(|ty| ty.name.as_str()),
            Some("String")
        );
    }

    #[test]
    fn parses_api_example() {
        let source = include_str!("../../../examples/api.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        assert_eq!(program.items.len(), 3);
    }

    #[test]
    fn parses_server_example() {
        let source = include_str!("../../../examples/server.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        assert_eq!(program.items.len(), 3);
    }

    #[test]
    fn parses_local_llm_example() {
        let source = include_str!("../../../examples/local-llm.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        assert_eq!(program.items.len(), 12);
        assert!(matches!(
            &program.items[0],
            Item::Import(import) if import.path == "operational-routes.oox"
        ));
    }

    #[test]
    fn parses_async_job_protocol_example() {
        let source = include_str!("../../../examples/async-job.oox");
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        assert_eq!(program.items.len(), 3);
    }

    #[test]
    fn parses_if_else_statement() {
        let source = r#"
            fn response(valid: Bool) -> String {
                if valid {
                    return "accepted";
                } else {
                    return "rejected";
                }
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let Item::Function(function) = &program.items[0] else {
            panic!("expected function");
        };
        assert!(matches!(
            &function.body.statements[0],
            Stmt::If {
                else_block: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn parses_while_statement() {
        let source = r#"
            fn main() {
                while false {
                    println("unreachable");
                }
            }
        "#;
        let mut parser = Parser::new(source).unwrap();
        let program = parser.parse_program().unwrap();
        let Item::Function(function) = &program.items[0] else {
            panic!("expected function");
        };
        assert!(matches!(function.body.statements[0], Stmt::While { .. }));
    }
}
