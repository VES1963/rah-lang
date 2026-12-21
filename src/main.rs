mod lexer {
    #[derive(Debug, Clone)]
    pub enum LexerTokenEnum {
        Exit,
        Semi,
        Return,
        Let,
        EEq,
        NEq,
        MThan,
        LThan,
        Or,
        And,
        BOr,
        BXor,
        SLeft,
        SRight,
        Eq,
        Add,
        Sub,
        Mul,
        PEq,
        SEq,
        MEq,
        DEq,
        Comma,
        Ampersand,
        Not,
        Div,
        LeftPar,
        RightPar,
        Remainder,
        IntLit(i64),
        UIntLit(u64),
        Ident(String),
        If,
        While,
        Extern,
        Fn,
        LeftWing,
        RightWing,
    }

    #[derive(Debug, Clone)]
    pub struct LexerToken {
        pub pos: (usize, usize),
        pub token: LexerTokenEnum,
    }

    pub struct Lexer<'a> {
        string: &'a str,
    }

    impl<'a> Lexer<'a> {
        pub fn new(string: &'a str) -> Self {
            Self { string }
        }

        fn construct_token(pos: (usize, usize), buf: &mut String, out: &mut Vec<LexerToken>) {
            match buf.as_str() {
                s if s.is_empty() => {}
                "exit" => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::Exit });
                    buf.clear();
                }
                "let" => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::Let });
                    buf.clear();
                }
                "return" => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::Return });
                    buf.clear();
                }
                "if" => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::If });
                    buf.clear()
                }
                "while" => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::While });
                    buf.clear()
                }
                "fn" => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::Fn });
                    buf.clear()
                }
                "extern" => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::Extern });
                    buf.clear()
                }
                s if let Ok(v) = s.parse::<i64>() => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::IntLit(v) });
                    buf.clear();
                }
                s if let Ok(v) = s.parse::<u64>() => {
                    out.push(LexerToken { pos, token: LexerTokenEnum::UIntLit(v) });
                    buf.clear();
                }
                _ => out.push(LexerToken { pos, token: LexerTokenEnum::Ident(std::mem::take(buf)) }),
            }
        }

        pub fn lex(&self) -> Result<Vec<LexerToken>, String> {
            let mut out: Vec<LexerToken> = Vec::new();
            let mut i: usize = 0;
            let chars: Vec<char> = self.string.chars().collect();
            let mut buf: String = String::new();
            let mut pos: (usize, usize) = (0, 0);
            while let Some(c) = chars.get(i) {
                match c {
                    c if c.is_alphanumeric() || *c == '_' => buf.push(*c),
                    c => {
                        Self::construct_token(pos, &mut buf, &mut out);
                        match c {
                            c if c.is_whitespace() => {}
                            ';' => out.push(LexerToken { pos, token: LexerTokenEnum::Semi }),
                            '/' => {
                                if '/' == *(chars.get(i - 1).ok_or("Unexpected '/' at beginning of file")?) {
                                    println!("//");
                                    while let Some(..) = chars.get(i + 1) {
                                        i += 1;
                                        if chars[i] == '\n' { break; }
                                    }
                                }
                            }
                            '=' => match out.last() {
                                Some(LexerToken {
                                         token:
                                         LexerTokenEnum::Add |
                                         LexerTokenEnum::Sub |
                                         LexerTokenEnum::Mul |
                                         LexerTokenEnum::Div |
                                         LexerTokenEnum::Eq  |
                                         LexerTokenEnum::Not,
                                         ..
                                    }
                                ) => {
                                    let LexerToken { pos, token } = out.pop().unwrap();
                                    match token {
                                        LexerTokenEnum::Add => {
                                            out.push(LexerToken { pos, token: LexerTokenEnum::PEq })
                                        }
                                        LexerTokenEnum::Sub => {
                                            out.push(LexerToken { pos, token: LexerTokenEnum::SEq })
                                        }
                                        LexerTokenEnum::Mul => {
                                            out.push(LexerToken { pos, token: LexerTokenEnum::MEq })
                                        }
                                        LexerTokenEnum::Div => {
                                            out.push(LexerToken { pos, token: LexerTokenEnum::DEq })
                                        }
                                        LexerTokenEnum::Eq => {
                                            out.push(LexerToken { pos, token: LexerTokenEnum::EEq })
                                        }
                                        LexerTokenEnum::Not => {
                                            out.push(LexerToken { pos, token: LexerTokenEnum::NEq })
                                        }
                                        _ => unreachable!()
                                    }
                                }
                                _ => out.push(LexerToken { pos, token: LexerTokenEnum::Eq })
                            },
                            '>' => {
                                if let Some(LexerToken { token: LexerTokenEnum::MThan, .. }) = out.last() {
                                    let pos = out.pop().unwrap().pos;
                                    out.push(LexerToken { pos, token: LexerTokenEnum::SRight })
                                } else {
                                    out.push(LexerToken { pos, token: LexerTokenEnum::MThan })
                                }
                            },
                            '<' => if let Some(LexerToken { token: LexerTokenEnum::LThan, .. }) = out.last() {
                                let pos = out.pop().unwrap().pos;
                                out.push(LexerToken { pos, token: LexerTokenEnum::SLeft })
                            } else {
                                out.push(LexerToken { pos, token: LexerTokenEnum::LThan })
                            }
                            '|' => {
                                if let Some(LexerToken { token: LexerTokenEnum::BOr, .. }) = out.last() {
                                    let pos = out.pop().unwrap().pos;
                                    out.push(LexerToken { pos, token: LexerTokenEnum::Or })
                                } else {
                                    out.push(LexerToken { pos, token: LexerTokenEnum::BOr })
                                }
                            },
                            '^' => out.push(LexerToken { pos, token: LexerTokenEnum::BXor }),
                            '+' => out.push(LexerToken { pos, token: LexerTokenEnum::Add }),
                            '-' => out.push(LexerToken { pos, token: LexerTokenEnum::Sub }),
                            '*' => out.push(LexerToken { pos, token: LexerTokenEnum::Mul }),
                            '!' => out.push(LexerToken { pos, token: LexerTokenEnum::Not }),
                            '&' => {
                                if let Some(LexerToken { token: LexerTokenEnum::Ampersand, .. }) = out.last() {
                                    let pos = out.pop().unwrap().pos;
                                    out.push(LexerToken { pos, token: LexerTokenEnum::And })
                                } else {
                                    out.push(LexerToken { pos, token: LexerTokenEnum::Ampersand })
                                }
                            },
                            '/' => out.push(LexerToken { pos, token: LexerTokenEnum::Div }),
                            '%' => out.push(LexerToken { pos, token: LexerTokenEnum::Remainder }),
                            '(' => out.push(LexerToken { pos, token: LexerTokenEnum::LeftPar }),
                            ')' => out.push(LexerToken { pos, token: LexerTokenEnum::RightPar }),
                            '{' => out.push(LexerToken { pos, token: LexerTokenEnum::LeftWing }),
                            '}' => out.push(LexerToken { pos, token: LexerTokenEnum::RightWing }),
                            ',' => out.push(LexerToken { pos, token: LexerTokenEnum::Comma }),
                            c => return Err(format!("Expected a token, found {pos:?}: {c:?}")),
                        }
                    }
                }
                if chars[i] == '\n' { pos.0 = 1; pos.1 += 1 }
                else { pos.0 += 1 }
                i += 1;
            }
            Self::construct_token(pos, &mut buf, &mut out);
            Ok(out)
        }
    }
}

mod parser {
    use super::lexer::*;

    #[derive(Debug, Copy, Clone)]
    enum OpEnum {
        MThan,
        LThan,
        BOr,
        BAnd,
        BXor,
        Or,
        And,
        SLeft,
        SRight,
        Eq,
        Add,
        PEq,
        Sub,
        SEq,
        Mul,
        MEq,
        Div,
        DEq,
        EEq,
        NEq,
        Not,
        Deref,
        AddrOf,
        Remainder,
        LeftPar,
        FnCall,
    }

    impl OpEnum {
        pub fn left_precedence(&self) -> usize {
            match self {
                Self::Add | Self::Sub | Self::BOr | Self::BAnd | Self::BXor => 3,
                Self::Mul | Self::Div | Self::Remainder | Self::SLeft | Self::SRight => 4,
                Self::EEq | Self::NEq | Self::MThan | Self::LThan => 2,
                Self::Or | Self::And => 1,
                Self::LeftPar | Self::Deref | Self::AddrOf | Self::FnCall | Self::Not  => 0,
                Self::Eq | Self::PEq | Self::SEq | Self::MEq | Self::DEq => 5,
            }
        }

        pub fn right_precedence(&self) -> usize {
            match self {
                Self::Eq | Self::PEq | Self::SEq | Self::MEq | Self::DEq => 2,
                Self::Deref | Self::AddrOf => 4,
                _ => self.left_precedence(),
            }
        }
    }

    #[derive(Debug, Clone)]
    pub enum ExprEnum {
        IntLit(i64),
        UIntLit(u64),
        Ident(String),
        Not(Box<Expr>),
        Deref(Box<Expr>),
        AddrOf(String),
        FnCall(String, Vec<Expr>),
        Assign { lhs: Box<Expr>, rhs: Box<Expr> },
        BOr { lhs: Box<Expr>, rhs: Box<Expr> },
        BAnd { lhs: Box<Expr>, rhs: Box<Expr> },
        BXor { lhs: Box<Expr>, rhs: Box<Expr> },
        Or { lhs: Box<Expr>, rhs: Box<Expr> },
        And { lhs: Box<Expr>, rhs: Box<Expr> },
        SLeft { lhs: Box<Expr>, rhs: Box<Expr> },
        SRight { lhs: Box<Expr>, rhs: Box<Expr> },
        Add { lhs: Box<Expr>, rhs: Box<Expr> },
        Sub { lhs: Box<Expr>, rhs: Box<Expr> },
        Mul { lhs: Box<Expr>, rhs: Box<Expr> },
        Div { lhs: Box<Expr>, rhs: Box<Expr> },
        EEq { lhs: Box<Expr>, rhs: Box<Expr> },
        NEq { lhs: Box<Expr>, rhs: Box<Expr> },
        MThan { lhs: Box<Expr>, rhs: Box<Expr> },
        LThan { lhs: Box<Expr>, rhs: Box<Expr> },
        Remainder { lhs: Box<Expr>, rhs: Box<Expr> },
    }

    #[derive(Debug, Clone)]
    pub struct Expr {
        pub pos: (usize, usize),
        pub expr: ExprEnum
    }

    #[derive(Debug, Clone)]
    pub enum FuncType {
        ExternDecl,
        Public { code: Body },
        Local { code: Body },
    }

    #[derive(Debug, Clone)]
    pub enum StmtEnum {
        Exit(Expr),
        Let(String, Expr),
        Return(Expr),
        Fn { name: String, id: usize, r#type: FuncType, args: Vec<String> },
        Expr(Expr),
        CodeBlock(Body),
        If { condition: Expr, code: Body, id: usize },
        While { condition: Expr, code: Body, id: usize },
    }

    #[derive(Debug, Clone)]
    pub struct Stmt {
        pub pos: (usize, usize),
        pub stmt: StmtEnum,
    }

    #[derive(Debug, Clone)]
    pub struct Body {
        pub stmts: Vec<Stmt>,
    }

    pub struct Parser<'a> {
        tokens: &'a [LexerToken],
    }

    impl<'a> Parser<'a> {
        pub fn new(tokens: &'a [LexerToken]) -> Self {
            Self { tokens }
        }

        fn reduce_ops(operations: &mut Vec<OpEnum>, operands: &mut Vec<Expr>, min_prec: usize) -> Result<(), String> {
            while let Some(&op) = operations.last() {
                if op.right_precedence() < min_prec { break }
                operations.pop();

                match op {
                    OpEnum::LeftPar | OpEnum::FnCall => return Err(format!("Reached suppossedly unreachable code: {op:?}")),
                    OpEnum::Eq | OpEnum::PEq | OpEnum::SEq | OpEnum::MEq | OpEnum::DEq => {
                        let Some(expr) = operands.pop() else {
                            return Err("Expected expression, found nothing".to_string())
                        };

                        let Some(lhs) = operands.pop() else {
                            return Err("Expected an identifier, found nothing".to_string())
                        };

                        let (lhs, pos) = match lhs {
                            lhs @ Expr { pos, expr: ExprEnum::Ident(..) | ExprEnum::Deref(..) } => (lhs, pos),
                            _ => return Err(format!("Expected an identifier, found {:?}: {:?}", lhs.pos, lhs.expr)),
                        };

                        match op {
                            OpEnum::Eq => operands.push(Expr { pos, expr: ExprEnum::Assign { lhs: Box::from(lhs), rhs: Box::from(expr) } }),
                            OpEnum::PEq => operands.push(Expr { pos, expr: ExprEnum::Assign {
                                lhs: Box::from(lhs.clone()),
                                rhs: Box::from( Expr {
                                    pos: expr.pos,
                                    expr: ExprEnum::Add { lhs: Box::from(lhs), rhs: Box::from(expr) }
                                })
                            } }),
                            OpEnum::SEq => operands.push(Expr { pos, expr: ExprEnum::Assign {
                                lhs: Box::from(lhs.clone()),
                                rhs: Box::from( Expr {
                                    pos: expr.pos,
                                    expr: ExprEnum::Sub { lhs: Box::from(lhs), rhs: Box::from(expr) }
                                })
                            } }),
                            OpEnum::MEq => operands.push(Expr { pos, expr: ExprEnum::Assign {
                                lhs: Box::from(lhs.clone()),
                                rhs: Box::from( Expr {
                                    pos: expr.pos,
                                    expr: ExprEnum::Mul { lhs: Box::from(lhs), rhs: Box::from(expr) }
                                })
                            } }),
                            OpEnum::DEq => operands.push(Expr { pos, expr: ExprEnum::Assign {
                                lhs: Box::from(lhs.clone()),
                                rhs: Box::from( Expr {
                                    pos: expr.pos,
                                    expr: ExprEnum::Div { lhs: Box::from(lhs), rhs: Box::from(expr) }
                                })
                            } }),
                            _ => unreachable!()
                        }
                    }
                    OpEnum::Not => {
                        let Some(expr) = operands.pop() else {
                            return Err("Expected expression, found nothing".to_string())
                        };
                        operands.push(Expr { pos: expr.pos, expr: ExprEnum::Not(Box::from(expr)) })
                    }
                    OpEnum::Deref => {
                        let Some(expr) = operands.pop() else {
                            return Err("Expected expression, found nothing".to_string())
                        };
                        operands.push(Expr { pos: expr.pos, expr: ExprEnum::Deref(Box::from(expr)) })
                    }
                    OpEnum::AddrOf => {
                        let Some(expr) = operands.pop() else {
                            return Err("Expected identifier, found nothing".to_string())
                        };
                        let Expr { pos, expr: ExprEnum::Ident(name) } = expr else {
                            return Err(format!("Expected identifier, found {:?}: {:?}", expr.pos, expr.expr))
                        };
                        operands.push(Expr { pos, expr: ExprEnum::AddrOf(name) })
                    }
                    OpEnum::Add |
                    OpEnum::Sub |
                    OpEnum::Mul |
                    OpEnum::Div |
                    OpEnum::EEq |
                    OpEnum::NEq |
                    OpEnum::BOr |
                    OpEnum::BAnd |
                    OpEnum::BXor |
                    OpEnum::Or |
                    OpEnum::And |
                    OpEnum::SLeft |
                    OpEnum::SRight |
                    OpEnum::MThan |
                    OpEnum::LThan |
                    OpEnum::Remainder => {
                        let (Some(rhs), Some(lhs)) = (operands.pop(), operands.pop()) else {
                            return Err("Expected expression, found nothing".to_string())
                        };
                        let pos = lhs.pos;
                        let (lhs, rhs) = (lhs.into(), rhs.into());
                        let expr = match op {
                            OpEnum::Add => ExprEnum::Add { lhs, rhs },
                            OpEnum::Sub => ExprEnum::Sub { lhs, rhs },
                            OpEnum::Mul => ExprEnum::Mul { lhs, rhs },
                            OpEnum::Div => ExprEnum::Div { lhs, rhs },
                            OpEnum::EEq => ExprEnum::EEq { lhs, rhs },
                            OpEnum::NEq => ExprEnum::NEq { lhs, rhs },
                            OpEnum::BOr => ExprEnum::BOr { lhs, rhs },
                            OpEnum::BAnd => ExprEnum::BAnd { lhs, rhs },
                            OpEnum::BXor => ExprEnum::BXor { lhs, rhs },
                            OpEnum::And => ExprEnum::And { lhs, rhs },
                            OpEnum::Or => ExprEnum::Or { lhs, rhs },
                            OpEnum::SLeft => ExprEnum::SLeft { lhs, rhs },
                            OpEnum::SRight => ExprEnum::SRight { lhs, rhs },
                            OpEnum::MThan => ExprEnum::MThan { lhs, rhs },
                            OpEnum::LThan => ExprEnum::LThan { lhs, rhs },
                            OpEnum::Remainder => ExprEnum::Remainder { lhs, rhs },
                            _ => unreachable!(),
                        };
                        operands.push(Expr { pos, expr });
                    }
                }
            }
            Ok(())
        }

        fn parse_expr(&self, i: &mut usize) -> Result<Expr, String> {
            let mut operands: Vec<Expr> = Vec::new();
            let mut operations: Vec<OpEnum> = Vec::new();
            let mut expecting_operand = true;
            let mut call_arg_counts: Vec<usize> = Vec::new();
            let mut call_has_arg: Vec<bool> = Vec::new();

            while let Some(token) = self.tokens.get(*i) {
                if expecting_operand {
                    match &token.token {
                        LexerTokenEnum::IntLit(v) => {
                            operands.push(Expr { pos: token.pos, expr: ExprEnum::IntLit(*v) });
                        }
                        LexerTokenEnum::UIntLit(v) => {
                            operands.push(Expr { pos: token.pos, expr: ExprEnum::UIntLit(*v) });
                        }
                        LexerTokenEnum::Ident(s) => {
                            operands.push(Expr { pos: token.pos, expr: ExprEnum::Ident(s.clone()) });
                        }
                        LexerTokenEnum::Not => {
                            operations.push(OpEnum::Not);
                            *i += 1;
                            continue
                        }
                        LexerTokenEnum::Mul => {
                            operations.push(OpEnum::Deref);
                            *i += 1;
                            continue
                        }
                        LexerTokenEnum::Ampersand => {
                            operations.push(OpEnum::AddrOf);
                            *i += 1;
                            continue
                        }
                        LexerTokenEnum::LeftPar => {
                            operations.push(OpEnum::LeftPar);
                            *i += 1;
                            continue
                        }
                        LexerTokenEnum::RightPar => {
                            if let Some(&OpEnum::FnCall) = operations.last() {
                                if call_arg_counts.last() == Some(&0) && call_has_arg.last() == Some(&false) {
                                    operations.pop();
                                    call_arg_counts.pop();
                                    call_has_arg.pop();
                                    expecting_operand = false;
                                    *i += 1;
                                    continue
                                }
                            }
                            return Err(format!("Expected expression, found {:?}: {:?}", token.pos, token.token));
                        }
                        _ => return Err(format!("Expected expression, found {:?}: {:?}", token.pos, token.token))
                    }
                    if let Some(has_arg) = call_has_arg.last_mut() {
                        *has_arg = true
                    }
                    expecting_operand = false;
                } else {
                    match &token.token {
                        LexerTokenEnum::LeftPar => {
                            let Some(Expr { pos, expr }) = operands.pop() else {
                                return Err(format!("Expected operation such as '+', found unexpected '(' {:?}", token.pos))
                            };
                            let ExprEnum::Ident(name) = expr else {
                                return Err(format!("Expected operation such as '+', found unexpected '(' {:?}", token.pos))
                            };
                            operands.push(Expr { pos, expr: ExprEnum::FnCall(name, Vec::new()) });
                            operations.push(OpEnum::FnCall);
                            call_arg_counts.push(0);
                            call_has_arg.push(false);
                            expecting_operand = true;
                        }
                        LexerTokenEnum::Comma => {
                            Self::reduce_ops(&mut operations, &mut operands, 1)?;
                            let Some(OpEnum::FnCall) = operations.last() else {
                                return Err(format!("Expected ',' inside function call {:?}", token.pos))
                            };
                            let Some(expr) = operands.pop() else {
                                return Err("No arguments found".to_string())
                            };
                            let call_idx = operands
                                .iter()
                                .rposition(|e| matches!(e.expr, ExprEnum::FnCall(..)))
                                .ok_or(format!("Could not find function call in operands {:?}", token.pos))?;

                            let ExprEnum::FnCall(_, args) = &mut operands[call_idx].expr else {
                                unreachable!()
                            };

                            args.push(expr);
                            if let Some(count) = call_arg_counts.last_mut() {
                                *count += 1;
                            }
                            if let Some(has_arg) = call_has_arg.last_mut() {
                                *has_arg = false;
                            }
                            expecting_operand = true;
                        }
                        LexerTokenEnum::RightPar => {
                            Self::reduce_ops(&mut operations, &mut operands, 1)?;
                            let Some(&prev_op) = operations.last() else {
                                return Err(format!("Unexpected ')' at {:?}", token.pos))
                            };
                            if let OpEnum::LeftPar = prev_op {
                                operations.pop();
                            } else if let OpEnum::FnCall = prev_op {
                                operations.pop();
                                call_arg_counts.pop();
                                call_has_arg.pop();
                                let Some(expr) = operands.pop() else {
                                    return Err("No arguments found".to_string())
                                };

                                let call_idx = operands
                                    .iter()
                                    .rposition(|e| matches!(e.expr, ExprEnum::FnCall(..)))
                                    .ok_or(format!("Could not find function call in operands {:?}", token.pos))?;

                                let ExprEnum::FnCall(_, args) = &mut operands[call_idx].expr else {
                                    unreachable!()
                                };
                                args.push(expr);
                            } else {
                                return Err(format!("Unexpected ')' at {:?}", token.pos))
                            }
                        }
                        _ => {
                            let incoming_op = match &token.token {
                                LexerTokenEnum::Eq => OpEnum::Eq,
                                LexerTokenEnum::PEq => OpEnum::PEq,
                                LexerTokenEnum::SEq => OpEnum::SEq,
                                LexerTokenEnum::MEq => OpEnum::MEq,
                                LexerTokenEnum::DEq => OpEnum::DEq,
                                LexerTokenEnum::EEq => OpEnum::EEq,
                                LexerTokenEnum::NEq => OpEnum::NEq,
                                LexerTokenEnum::BOr => OpEnum::BOr,
                                LexerTokenEnum::Ampersand => OpEnum::BAnd,
                                LexerTokenEnum::BXor => OpEnum::BXor,
                                LexerTokenEnum::Or => OpEnum::Or,
                                LexerTokenEnum::And => OpEnum::And,
                                LexerTokenEnum::MThan => OpEnum::MThan,
                                LexerTokenEnum::LThan => OpEnum::LThan,
                                LexerTokenEnum::SLeft => OpEnum::SLeft,
                                LexerTokenEnum::SRight => OpEnum::SRight,
                                LexerTokenEnum::Add => OpEnum::Add,
                                LexerTokenEnum::Sub => OpEnum::Sub,
                                LexerTokenEnum::Mul => OpEnum::Mul,
                                LexerTokenEnum::Div => OpEnum::Div,
                                LexerTokenEnum::Remainder => OpEnum::Remainder,
                                _ => break
                            };

                            Self::reduce_ops(&mut operations, &mut operands, incoming_op.left_precedence())?;
                            operations.push(incoming_op);
                            expecting_operand = true;
                        }
                    }
                }
                *i += 1;
            }

            if expecting_operand {
                return Err("Unexpected end of expression".to_string())
            }

            Self::reduce_ops(&mut operations, &mut operands, 0)?;

            if operations.iter().any(|op| matches!(op, OpEnum::LeftPar | OpEnum::FnCall)) {
                return Err("Unclosed '('".to_string());
            }

            operands.pop().ok_or("Empty expression".to_string())
        }

        pub fn parse(&self) -> Result<Body, String> {
            let mut out: Vec<Body> = Vec::from([Body { stmts: Vec::new() }]);
            let mut next_id: usize = 3;
            let mut i: usize = 0;

            while let Some(token) = self.tokens.get(i) {
                i += 1;
                match &token.token {
                    LexerTokenEnum::Semi => {},
                    LexerTokenEnum::LeftWing => out.push(Body { stmts: Vec::new() }),
                    LexerTokenEnum::RightWing => {
                        let body = out.pop().ok_or("There are more '}' than '{'")?;
                        out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::CodeBlock(body) })
                    },
                    LexerTokenEnum::Exit => out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::Exit(self.parse_expr(&mut i)?) }),
                    LexerTokenEnum::Return => out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::Return(self.parse_expr(&mut i)?) }),
                    LexerTokenEnum::Let => {
                        let name = {
                            let Some(LexerToken { pos, token }) = self.tokens.get(i) else {
                                return Err("Expected identifier, found nothing".to_string())
                            };
                            let LexerTokenEnum::Ident(name) = token else {
                                return Err(format!("Expected an identifier, found {:?}: {:?}", pos, token))
                            };
                            name
                        };
                        {
                            let Some(LexerToken { pos, token }) = self.tokens.get(i + 1) else {
                                return Err("Expected '=', found nothing".to_string())
                            };
                            let LexerTokenEnum::Eq = token else {
                                return Err(format!("Expected '=', found {pos:?}: {token:?}" ))
                            };
                        }
                        i += 2;
                        out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::Let(name.clone(), self.parse_expr(&mut i)?) })
                    }
                    LexerTokenEnum::If => {
                        let Some(Stmt { pos, stmt }) = out.last_mut().unwrap().stmts.pop() else {
                            return Err("Expected code block before if statement, found nothing".to_string())
                        };
                        let StmtEnum::CodeBlock(body) = stmt else {
                            return Err(format!("Expected code block before if statement, found {pos:?}: {stmt:?}"))
                        };
                        out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::If { condition: self.parse_expr(&mut i)?, code: body, id: next_id } });
                        next_id += 1;
                    }
                    LexerTokenEnum::While => {
                        let Some(Stmt { pos, stmt }) = out.last_mut().unwrap().stmts.pop() else {
                            return Err("Expected code block before while statement, found nothing".to_string())
                        };
                        let StmtEnum::CodeBlock(body) = stmt else {
                            return Err(format!("Expected code block before while statement, found {pos:?}: {stmt:?}"))
                        };
                        out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::While { condition: self.parse_expr(&mut i)?, code: body, id: next_id } });
                        next_id += 1;
                    }
                    LexerTokenEnum::Fn => {
                        let Some(LexerToken { pos, token: name_tok }) = self.tokens.get(i) else {
                            return Err("Expected function name, found nothing".to_string())
                        };
                        let LexerTokenEnum::Ident(name) = name_tok else {
                            return Err(format!("Expected function name, found {pos:?}: {name_tok:?}"))
                        };
                        i += 1;
                        if let Some(Stmt { stmt, .. }) = out.last_mut().unwrap().stmts.last() && let StmtEnum::CodeBlock(..) = stmt {
                            let Stmt { stmt: StmtEnum::CodeBlock(body), .. } = out.last_mut().unwrap().stmts.pop().unwrap() else {
                                unreachable!()
                            };
                            out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::Fn { name: name.clone(), id: next_id, r#type: FuncType::Local { code: body }, args: Vec::new() } })
                        } else {
                            let Some(LexerToken { pos, token: ext_tok }) = self.tokens.get(i) else {
                                return Err("Expected extern statement when not declaring function, found nothing".to_string())
                            };
                            let LexerTokenEnum::Extern = ext_tok else {
                                return Err(format!("Expected extern statement when not declaring function, found {pos:?}: {ext_tok:?}"))
                            };
                            i += 1;
                            out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::Fn { name: name.clone(), id: next_id, r#type: FuncType::ExternDecl, args: Vec::new() } })
                        };
                        next_id += 1;
                    }
                    LexerTokenEnum::Comma => {
                        if let Some(Stmt { stmt: StmtEnum::Fn { args, .. }, .. }) = out.last_mut().unwrap().stmts.last_mut() {
                            let Some(LexerToken { pos, token }) = self.tokens.get(i) else {
                                return Err("Expected identifier after ',' after function declaration".to_string())
                            };
                            let LexerTokenEnum::Ident(name) = token else {
                                return Err(format!("Expected identifier after ',' after function declaration, found {pos:?}: {token:?}"))
                            };
                            i += 1;
                            args.push(name.clone())
                        } else {
                            return Err(format!("Expected statement or expression, found {:?}: {:?}", token.pos, token.token))
                        }
                    }
                    LexerTokenEnum::Extern => {
                        let Some(Stmt { pos, stmt }) = out.last_mut().unwrap().stmts.pop() else {
                            return Err("Expected function declaration before extern statement, found nothing".to_string())
                        };
                        let StmtEnum::Fn { name, id, r#type: FuncType::Local { code }, args } = stmt else {
                            return Err(format!("Expected local function declaration before extern statement, found {pos:?}: {stmt:?}"))
                        };
                        out.last_mut().unwrap().stmts.push(Stmt { pos, stmt: StmtEnum::Fn { name, id, r#type: FuncType::Public { code }, args } })
                    }
                    _ => {
                        i -= 1;
                        out.last_mut().unwrap().stmts.push(Stmt { pos: token.pos, stmt: StmtEnum::Expr(self.parse_expr( & mut i) ?) });
                    }
                }
            }
            if out.len() > 1 {
                return Err("There are more '{' than there are '}'".to_string())
            }
            let Some(body) = out.pop() else {
                return Err("There are more '}' than '{'".to_string())
            };
            Ok(body)
        }
    }
}

mod assembler {
    use crate::parser;
    use super::parser::*;

    enum Task<'a> {
        ExecStmt(&'a Stmt),
        EvalExpr(&'a Expr),
        EvalAddr(&'a Expr),

        EmitReturn,
        EmitExit,
        EmitLet(&'a str),
        EmitAssign,
        EmitDeref,
        EmitAdd,
        EmitSub,
        EmitMul,
        EmitDiv,
        EmitNot,
        EmitEEq,
        EmitNEq,
        EmitMThan,
        EmitLThan,
        EmitBOr,
        EmitBAnd,
        EmitBXor,
        EmitOr,
        EmitAnd,
        EmitSLeft,
        EmitSRight,
        EmitRemainder,
        EmitStartBlock,
        EmitEndBlock,
        EmitLabel(String),
        EmitJumpStart(usize),
        EmitJumpEnd(usize),
        EmitIfStart(usize),
        EmitIfEnd(usize),
        EmitWhileStart(usize),
        EmitWhileEval(usize),
        EmitWhileEnd(usize),
        EmitFnCall(&'a str, usize),
        EmitPopStack,
        EmitLoadArg(&'a str, usize),
        EmitFnStart,
        EmitFnEnd,
    }

    struct StackVal<'a> {
        name: &'a str,
        base_offset: isize,
    }

    struct AssemblerContext<'a> {
        vars: Vec<Vec<StackVal<'a>>>,
        stack_ptr: Vec<usize>,
    }

    impl<'a> AssemblerContext<'a> {
        pub fn base_offset(&self, name: &str) -> Result<isize, String> {
            let mut iterator = self.vars.iter().zip(self.stack_ptr.iter()).rev();
            if let Some(val) = iterator.next().unwrap().0.iter().find(|v| v.name == name) {
                Ok(val.base_offset)
            } else {
                let mut offset: isize = 0;
                for stack_vals in iterator {
                    offset += *stack_vals.1 as isize + 16;
                    let Some(value) = stack_vals.0.iter().find(|v| v.name == name) else {
                        continue;
                    };
                    return Ok(offset + value.base_offset);
                }
                Err(format!("No variable {name:?} defined"))
            }
        }
    }

    pub enum FuncType<'a> {
        Extern(&'a str),
        Local(&'a str),
        None,
    }

    #[derive(Debug, Copy, Clone)]
    pub enum Targets {
        Aarch64Macos,
        Aarch64Linux,
    }

    pub struct Assembler<'a> {
        ast: &'a Body,
    }

    impl<'a> Assembler<'a> {
        pub fn new(ast: &'a Body) -> Self {
            Self { ast }
        }

        pub fn assemble(&self, target_arch: Targets, r#type: FuncType ) -> Result<String, String> {
            let mut context = AssemblerContext { vars: Vec::from([Vec::new()]), stack_ptr: Vec::from([0]) };
            #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
            let mut out = match target_arch {
                Targets::Aarch64Macos => match r#type {
                    FuncType::Extern(name) => String::from(format!(concat!(
                    ".text\n",
                    ".global {}\n",
                    ".align 2\n",
                    "{}:\n",
                    "   mov x29, sp\n",
                    ), name, name)),
                    FuncType::Local(name) => String::from(format!(concat!(
                    ".text\n",
                    ".align 2\n",
                    "{}:\n",
                    "   mov x29, sp\n",
                    ), name)),
                    FuncType::None => String::new()
                },
                Targets::Aarch64Linux => match r#type {
                    FuncType::Extern(name) => String::from(format!(concat!(
                    ".text\n",
                    ".type {}, %func\n",
                    ".global {}\n",
                    ".align 2\n",
                    "{}:\n",
                    "   mov x29, sp\n",
                    ), name, name, name)),
                    FuncType::Local(name) => String::from(format!(concat!(
                    ".text\n",
                    ".type {}, %func\n",
                    ".align 2\n",
                    "{}:\n",
                    "   mov x29, sp\n",
                    ), name, name)),
                    FuncType::None => String::new()
                }
            };
            let mut task_stack: Vec<Task<'a>> = self.ast.stmts
                .iter()
                .rev()
                .map(Task::ExecStmt)
                .collect();

            while let Some(task) = task_stack.pop() {
                match task {
                    Task::ExecStmt(stmt) => match &stmt.stmt {
                        StmtEnum::Exit(expr) => {
                            task_stack.push(Task::EmitExit);
                            task_stack.push(Task::EvalExpr(expr));
                        }
                        StmtEnum::Return(expr) => {
                            task_stack.push(Task::EmitReturn);
                            task_stack.push(Task::EvalExpr(expr));
                        }
                        StmtEnum::Let(name, expr) => {
                            task_stack.push(Task::EvalExpr(expr));
                            task_stack.push(Task::EmitLet(name));
                        }
                        StmtEnum::Expr(expr) => {
                            task_stack.push(Task::EmitPopStack);
                            task_stack.push(Task::EvalExpr(expr));
                        }
                        StmtEnum::CodeBlock(body) => {
                            task_stack.push(Task::EmitEndBlock);
                            task_stack.append(&mut body.stmts
                                .iter()
                                .rev()
                                .map(Task::ExecStmt)
                                .collect()
                            );
                            task_stack.push(Task::EmitStartBlock);
                        }
                        StmtEnum::If { condition, code, id } => {
                            task_stack.push(Task::EmitIfEnd(*id));
                            task_stack.push(Task::EmitEndBlock);
                            task_stack.append(&mut code.stmts
                                .iter()
                                .rev()
                                .map(Task::ExecStmt)
                                .collect()
                            );
                            task_stack.push(Task::EmitStartBlock);
                            task_stack.push(Task::EmitIfStart(*id));
                            task_stack.push(Task::EvalExpr(condition));
                        }
                        StmtEnum::While { condition, code, id } => {
                            task_stack.push(Task::EmitWhileEnd(*id));
                            task_stack.push(Task::EmitEndBlock);
                            task_stack.append(&mut code.stmts
                                .iter()
                                .rev()
                                .map(Task::ExecStmt)
                                .collect()
                            );
                            task_stack.push(Task::EmitStartBlock);
                            task_stack.push(Task::EmitWhileEval(*id));
                            task_stack.push(Task::EvalExpr(condition));
                            task_stack.push(Task::EmitWhileStart(*id));
                        }
                        StmtEnum::Fn { name, id, r#type, args } => {
                            match r#type {
                                parser::FuncType::Local { code } | parser::FuncType::Public { code } => {
                                    task_stack.push(Task::EmitJumpEnd(*id));
                                    task_stack.push(Task::EmitFnEnd);
                                    task_stack.append(&mut code.stmts
                                        .iter()
                                        .rev()
                                        .map(Task::ExecStmt)
                                        .collect()
                                    );
                                    let mut arg_id = 0;
                                    task_stack.append(&mut args
                                        .iter()
                                        .map(|arg| {
                                            arg_id += 1;
                                            Task::EmitLoadArg(arg, arg_id)
                                        }).collect()
                                    );
                                    task_stack.push(Task::EmitFnStart);
                                    match r#type {
                                        parser::FuncType::Local { .. } => task_stack.push(Task::EmitLabel(name.clone())),
                                        parser::FuncType::Public { .. } => task_stack.push(Task::EmitLabel(
                                            match target_arch {
                                                Targets::Aarch64Macos => format!(concat!(".global {}\n", "{}"), name, name),
                                                Targets::Aarch64Linux => format!(concat!(
                                                "   .type {}, %func\n", ".global {}\n", "{}"), name, name, name),
                                            })),
                                        _ => unreachable!()
                                    }
                                    task_stack.push(Task::EmitJumpStart(*id));
                                }
                                parser::FuncType::ExternDecl => {}
                            }
                        }
                    }
                    Task::EvalExpr(expr) => match &expr.expr {
                        ExprEnum::IntLit(v) => {
                            out.push_str(&match target_arch {
                                Targets::Aarch64Macos |
                                Targets::Aarch64Linux => format!(concat!(
                                "   // Expr IntLit {}\n",
                                "   ldr x0, ={}\n",
                                "   str x0, [sp], #-16\n",
                                ), v, v)
                            })
                        }
                        ExprEnum::UIntLit(v) => {
                            out.push_str(&match target_arch {
                                Targets::Aarch64Macos |
                                Targets::Aarch64Linux => format!(concat!(
                                "   // Expr UIntLit {}\n",
                                "   ldr x0, ={}\n",
                                "   str x0, [sp], #-16\n",
                                ), v, v)
                            })
                        }
                        ExprEnum::Ident(name) => {
                            out.push_str(&match target_arch {
                                Targets::Aarch64Macos |
                                Targets::Aarch64Linux => format!(concat!(
                                "   // Expr Ident {}\n",
                                "   ldr x0, [x29, #{}]\n",
                                "   str x0, [sp], #-16\n",
                                ), name, context.base_offset(name)?)})
                        }
                        ExprEnum::Assign { lhs, rhs } => {
                            task_stack.push(Task::EmitAssign);
                            task_stack.push(Task::EvalAddr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::EEq { lhs, rhs } => {
                            task_stack.push(Task::EmitEEq);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::NEq { lhs, rhs } => {
                            task_stack.push(Task::EmitNEq);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::MThan { lhs, rhs } => {
                            task_stack.push(Task::EmitMThan);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::LThan { lhs, rhs } => {
                            task_stack.push(Task::EmitLThan);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::SLeft { lhs, rhs } => {
                            task_stack.push(Task::EmitSLeft);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::SRight { lhs, rhs } => {
                            task_stack.push(Task::EmitSRight);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::BOr { lhs, rhs } => {
                            task_stack.push(Task::EmitBOr);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::BAnd { lhs, rhs } => {
                            task_stack.push(Task::EmitBAnd);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::BXor { lhs, rhs } => {
                            task_stack.push(Task::EmitBXor);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::Or { lhs, rhs } => {
                            task_stack.push(Task::EmitOr);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::And { lhs, rhs } => {
                            task_stack.push(Task::EmitAnd);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::Add { lhs, rhs } => {
                            task_stack.push(Task::EmitAdd);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::Sub { lhs, rhs } => {
                            task_stack.push(Task::EmitSub);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::Mul { lhs, rhs } => {
                            task_stack.push(Task::EmitMul);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::Div { lhs, rhs } => {
                            task_stack.push(Task::EmitDiv);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::Remainder { lhs, rhs } => {
                            task_stack.push(Task::EmitRemainder);
                            task_stack.push(Task::EvalExpr(lhs));
                            task_stack.push(Task::EvalExpr(rhs));
                        }
                        ExprEnum::Not(expr) => {
                            task_stack.push(Task::EmitNot);
                            task_stack.push(Task::EvalExpr(expr));
                        }
                        ExprEnum::Deref(expr) => {
                            task_stack.push(Task::EmitDeref);
                            task_stack.push(Task::EvalExpr(expr));
                        }
                        ExprEnum::AddrOf(_) => {
                            task_stack.push(Task::EvalAddr(expr));
                        }
                        ExprEnum::FnCall(name, args) => {
                            task_stack.push(Task::EmitFnCall(name, args.len()));
                            task_stack.append(
                                &mut args
                                    .iter()
                                    .rev()
                                    .map(Task::EvalExpr)
                                    .collect()
                            );
                        }
                    }
                    Task::EmitExit => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos => concat!(
                            "   // Exit\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   mov x16, #1\n",
                            "   svc #0x80\n",
                            ),
                            Targets::Aarch64Linux => concat!(
                            "   // Exit\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   mov x8, #93\n",
                            "   svc #0\n",
                            )
                        })
                    }
                    Task::EmitLet(name) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => format!("   // Let {name}\n")
                        });
                        context.vars.last_mut().ok_or("No scope found")?.push(StackVal { name, base_offset: -(*context.stack_ptr.last().ok_or("No stack found")? as isize) });
                        *(context.stack_ptr.last_mut().ok_or("No stack found")?) += 16;
                    }
                    Task::EvalAddr(expr) => {
                        match &expr.expr {
                            ExprEnum::Ident(name) => {
                                out.push_str(&match target_arch {
                                    Targets::Aarch64Macos |
                                    Targets::Aarch64Linux => format!(concat!(
                                    "   // Eval Addr {}\n",
                                    "   ldr x0, ={}\n",
                                    "   add x0, x0, x29\n",
                                    "   str x0, [sp], #-16\n",
                                    ), name, context.base_offset(name)?)
                                })
                            }
                            ExprEnum::Deref(expr) => task_stack.push(Task::EvalExpr(expr)),
                            ExprEnum::AddrOf(name) => {
                                out.push_str(&match target_arch {
                                    Targets::Aarch64Macos |
                                    Targets::Aarch64Linux => format!(concat!(
                                    "   // Eval Addr {}\n",
                                    "   ldr x0, ={}\n",
                                    "   add x0, x0, x29\n",
                                    "   str x0, [sp], #-16\n",
                                    ), name, context.base_offset(name)?)
                                })
                            }
                            _ => task_stack.push(Task::EvalExpr(expr))
                        }
                    }
                    Task::EmitAssign => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Assign\n",
                            "   ldr x0, [sp, #16]! // Lhs\n",
                            "   ldr x1, [sp, #16] // Rhs\n",
                            "   str x1, [x0]\n",
                            )
                        })
                    }
                    Task::EmitEEq => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // EEq\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   cmp x0, x1\n",
                            "   csetm x0, eq\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitNEq => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // EEq\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   cmp x0, x1\n",
                            "   csetm x0, ne\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitOr => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Or\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   orr  x0, x0, x1\n",
                            "   cmp x0, #0\n",
                            "   csetm x0, ne\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitAnd => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // And\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   cmp   x0, #0\n",
                            "   ccmp  x1, #0, #4, ne\n",
                            "   csetm x0, ne\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitMThan => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // EEq\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   cmp x0, x1\n",
                            "   csetm x0, gt\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitLThan => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // EEq\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   cmp x0, x1\n",
                            "   csetm x0, lt\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitSLeft => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Shift Left\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   lsl x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitSRight => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Shift Left\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   lsr x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitBOr => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Shift Left\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   orr x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitBAnd => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Shift Left\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   and x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitBXor => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Shift Left\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   eor x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitAdd => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Add\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   add x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitSub => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Sub\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   sub x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitMul => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Mul\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   mul x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitDiv => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Div\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   sdiv x0, x0, x1\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitRemainder => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Remainder\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   ldr x1, [sp, #16]\n",
                            "   sdiv x2, x0, x1\n",
                            "   msub x0, x2, x1, x0\n",
                            "   str x0, [sp, #16]\n",
                            )
                        });
                    }
                    Task::EmitNot => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Not\n",
                            "   ldr x0, [sp, #16]\n",
                            "   mvn x0, x0\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitDeref => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Deref\n",
                            "   ldr x0, [sp, #16]\n",
                            "   ldr x0, [x0]\n",
                            "   str x0, [sp, #16]\n",
                            )
                        })
                    }
                    Task::EmitStartBlock => {
                        context.vars.push(Vec::new());
                        context.stack_ptr.push(0);
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Start Block\n",
                            "   stp x29, x30, [sp], #-16\n",
                            "   mov x29, sp\n",
                            )
                        })
                    }
                    Task::EmitEndBlock => {
                        for var in context.vars.pop().ok_or("No scope found")? {
                            out.push_str(&match target_arch {
                                Targets::Aarch64Macos |
                                Targets::Aarch64Linux => format!(concat!(
                                "   // Drop {}\n",
                                "   add sp, sp, #16\n",
                                ), var.name)
                            })
                        }
                        context.stack_ptr.pop();
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // End Block\n",
                            "   ldp x29, x30, [sp, #16]!\n",
                            )
                        })
                    }
                    Task::EmitIfStart(id) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos => format!(concat!(
                            "   // If Start\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   cbnz x0, 1f\n",
                            "   adrp x0, {}f@PAGE\n",
                            "   add x0, x0, {}f@PAGEOFF\n",
                            "   br x0\n",
                            "1:\n",
                            ), id, id),
                            Targets::Aarch64Linux => format!(concat!(
                            "   // If Start\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   cbnz x0, 1f\n",
                            "   adrp x0, {}f\n",
                            "   add x0, x0, :lo12:{}f\n",
                            "   br x0\n",
                            "1:\n",
                            ), id, id)
                        })
                    }
                    Task::EmitIfEnd(id) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => format!(concat!(
                            "   // If End\n",
                            "{}:\n",
                            ), id)
                        })
                    }
                    Task::EmitWhileStart(id) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => format!(concat!(
                            "   // While Start\n",
                            "{}:\n",
                            ), id)
                        })
                    }
                    Task::EmitWhileEval(id) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos => format!(concat!(
                            "   // While Eval\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   cbnz x0, 1f\n",
                            "   adrp x0, {}f@PAGE\n",
                            "   add x0, x0, {}f@PAGEOFF\n",
                            "   br x0\n",
                            "1:\n",
                            ), id, id),
                            Targets::Aarch64Linux => format!(concat!(
                            "   // While Eval\n",
                            "   ldr x0, [sp, #16]!\n",
                            "   cbnz x0, 1f\n",
                            "   adrp x0, {}f\n",
                            "   add x0, x0, :lo12:{}f\n",
                            "   br x0\n",
                            "1:\n",
                            ), id, id)
                        })
                    }
                    Task::EmitWhileEnd(id) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos => format!(concat!(
                            "   // While End\n",
                            "   adrp x0, {}b@PAGE // {}b\n",
                            "   add x0, x0, {}b@PAGEOFF // {}b\n",
                            "   br x0\n",
                            "{}:\n",
                            ), id, id, id, id, id),
                            Targets::Aarch64Linux => format!(concat!(
                            "   // While End\n",
                            "   adrp x0, {}b\n",
                            "   add x0, x0, :lo12:{}b\n",
                            "   br x0\n",
                            "{}:\n",
                            ), id, id, id)
                        })
                    }
                    Task::EmitPopStack => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Pop Stack Val\n",
                            "   ldr xzr, [sp, #16]!\n",
                            )
                        })
                    }
                    Task::EmitLabel(name) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => format!("{name}:\n")
                        })
                    }
                    Task::EmitJumpStart(id) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos => format!(concat!(
                            "   // Jump Start\n",
                            "   adrp x0, {}f@PAGE\n",
                            "   add x0, x0, {}f@PAGEOFF\n",
                            "   br x0\n",
                            ), id, id),
                            Targets::Aarch64Linux => format!(concat!(
                            "   // Jump Start\n",
                            "   adrp x0, {}f\n",
                            "   add x0, x0, :lo12:{}f\n",
                            "   br x0\n",
                            ), id, id)
                        })
                    }
                    Task::EmitJumpEnd(id) => {
                        task_stack.push(Task::EmitLabel(id.to_string()))
                    }
                    Task::EmitFnCall(name, argc) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos => format!(concat!(
                            "   // Fn Call\n",
                            "   adrp x0, {}@PAGE\n",
                            "   add x0, x0, {}@PAGEOFF\n",
                            "   str x30, [sp], #-16\n",
                            "   blr x0\n",
                            "   ldr x30, [sp, #16]!\n",
                            ), name, name),
                            Targets::Aarch64Linux => format!(concat!(
                            "   // Fn Call\n",
                            "   adrp x0, {}\n",
                            "   add x0, x0, :lo12:{}\n",
                            "   str x30, [sp], #-16\n",
                            "   blr x0\n",
                            "   ldr x30, [sp, #16]!\n",
                            ), name, name)
                        });
                        for _ in 0..argc {
                            out.push_str(match target_arch {
                                Targets::Aarch64Macos |
                                Targets::Aarch64Linux => "   add sp, sp, #16\n"
                            });
                        }
                        out.push_str(match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => "   str x0, [sp], #-16\n"
                        });
                    }
                    Task::EmitLoadArg(name, id) => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => format!(concat!(
                            "   // Load Arg {}\n",
                            "   ldr x0, [x29, #{}]\n",
                            "   str x0, [sp], #-16\n",
                            ), name, (id + 2) * 16)
                        });

                        context.vars.last_mut().ok_or("No scope found")?.push(StackVal { name, base_offset: -(*context.stack_ptr.last().ok_or("No stack found")? as isize) });
                        *(context.stack_ptr.last_mut().ok_or("No stack found")?) += 16;
                    }
                    Task::EmitReturn => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Result\n",
                            "   ldr x0, [sp, #16]!\n",
                            )
                        });
                        for var in context.vars.pop().ok_or("No scope found")? {
                            out.push_str(&match target_arch {
                                Targets::Aarch64Macos |
                                Targets::Aarch64Linux => format!(concat!(
                                "   // Drop {}\n",
                                "   add sp, sp, #16\n",
                                ), var.name)
                            })
                        };
                        context.stack_ptr.pop();
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Return\n",
                            "   ldp x29, x30, [sp, #16]!\n",
                            "   ret\n",
                            )
                        })
                    }
                    Task::EmitFnStart => {
                        context.vars.push(Vec::new());
                        context.stack_ptr.push(0);
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Fn Start\n",
                            "   stp x29, x30, [sp], #-16\n",
                            "   mov x29, sp\n",
                            )
                        })
                    }
                    Task::EmitFnEnd => {
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // No Result\n",
                            "   eor x0, x0, x0\n",
                            )
                        });
                        for var in context.vars.pop().ok_or("No scope found")? {
                            out.push_str(&match target_arch {
                                Targets::Aarch64Macos |
                                Targets::Aarch64Linux => format!(concat!(
                                "   // Drop {}\n",
                                "   add sp, sp, #16\n",
                                ), var.name)
                            })
                        };
                        context.stack_ptr.pop();
                        out.push_str(&match target_arch {
                            Targets::Aarch64Macos |
                            Targets::Aarch64Linux => concat!(
                            "   // Return\n",
                            "   ldp x29, x30, [sp, #16]!\n",
                            "   ret\n",
                            )
                        })
                    }
                }
            }
            Ok(out)
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args();
    args.next();

    let mut filename = args.next().ok_or("Expected source file path as first argument")?;
    let mut output = None;
    let mut debug = false;
    let mut main = true;
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    let mut target = assembler::Targets::Aarch64Macos;
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    let mut target = assembler::Targets::Aarch64Linux;

    while let Some(flag) = args.next() {
        match flag.as_str() {
            "-o" => output = Some(std::path::PathBuf::from(args.next().ok_or::<Box<dyn std::error::Error>>("Expected output path".into())?)),
            "-d" => debug = true,
            "-no_main" => main = false,
            "-target" => target = {
                let Some(next) = args.next() else {
                    return Err("Expected target (eg. aarch64-macos)".into())
                };
                match next.to_lowercase().as_str() {
                    "aarch64-macos" => assembler::Targets::Aarch64Macos,
                    "aarch64-linux" => assembler::Targets::Aarch64Linux,
                    _ => return Err(format!("{} is not a valid target architecture", next).into())
                }
            },
            "--" => {
                break
            }
            _ => return Err(format!("Invalid flag {flag:?}").into())
        }
    }

    let filepath = std::path::PathBuf::from(&filename);
    let file = std::fs::read_to_string(&filepath)?;
    if debug { println!("file {filename}:\n{file}") }

    let lexer = lexer::Lexer::new(&file);
    let lexed = lexer.lex()?;
    if debug { println!("tokens {filename}:\n{lexed:#?}") }

    let parser = parser::Parser::new(&lexed);
    let treed = parser.parse()?;
    if debug { println!("tree {filename}:\n{:#?}", treed.stmts) }

    let asser = assembler::Assembler::new(&treed);
    let assed = asser.assemble(target, if main { match target {
        assembler::Targets::Aarch64Macos => assembler::FuncType::Extern("_main"),
        assembler::Targets::Aarch64Linux => assembler::FuncType::Extern("_start"),
    } } else { assembler::FuncType::None })?;
    if debug { println!("assembly {filename}:\n{assed}") }

    let temp_asm_file = std::env::temp_dir().join(std::path::PathBuf::from(filepath.file_name().unwrap()).with_extension("s"));
    if debug { println!("temp_asm_file: {:?}", temp_asm_file) }

    let out = if let Some(path) = output { path } else { filepath.with_extension("") };

    let gcc_out = if !debug {
        std::fs::write(&temp_asm_file, assed)?;

        let out = std::process::Command::new("gcc")
            .arg(&temp_asm_file)
            .arg("-o")
            .arg(&out)
            .args(args)
            .output()?;

        std::fs::remove_file(temp_asm_file)?;
        out
    } else {
        std::fs::write(&out.with_extension("s"), assed)?;

        println!("Assembly file: {:?}", out.with_extension("s"));

        std::process::Command::new("gcc")
            .arg(&out.with_extension("s"))
            .arg("-o")
            .arg(&out)
            .args(args)
            .output()?
    };

    if !gcc_out.status.success() {
        println!("{}", str::from_utf8(&gcc_out.stderr).expect("Failed to write error message from gcc"));
        return Err("Gcc failed to assemble program".into());
    }

    Ok(())
}