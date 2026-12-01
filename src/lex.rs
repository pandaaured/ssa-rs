/// Lexing error type. While lexing, we either encounter an unknown word (token
/// in an inappropriate place), or an unexpected byte.
#[derive(Debug, thiserror::Error)]
pub enum LexError {
    #[error("Unrecognized word {word:?} at byte {offset}")]
    UnknownWord {
        word: String, offset: usize
    },

    #[error("Unexpected byte 0x{byte:02x} at byte {offset}")]
    UnexpectedByte {
        byte: u8, offset: usize
    }
}

/// Our lexer for LLVM IR. The source string is stored in src and we create a
/// slice so that we can iterate over the bytes our string contains. We push
/// tokens onto the lexer once we are done.
pub struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    tokens: Vec<TokenKind>
}

impl<'a> Lexer<'a> {
    /// The primary lexer routine. Takes in a bytestream representation of an LLVM IR
    /// file and returns a vector of tokens or otherwise errors.
    pub fn lex(mut self) -> Result<Vec<TokenKind>, LexError> {
        while !self.at_end() {
            let start = self.pos;
            let c = self.advance();
            let kind = match c {
                b' ' | b'\t' | b'\n' | b'\r' => continue,

                b';' => {
                    self.advance_past_comment();
                    continue;
                }

                b'@' => self.lex_global_sigil(),
                b'%' => self.lex_local_sigil(),

                b'a'..=b'z' | b'A'..=b'Z' | b'_' =>
                    self.lex_word(start)?,

                b'0'..=b'9' | b'-' => self.lex_number(start),

                b'(' => TokenKind::Lparen,
                b')' => TokenKind::Rparen,
                b'{' => TokenKind::Lbrace,
                b'}' => TokenKind::Rbrace,

                _ => { return Err(LexError::UnexpectedByte {
                    byte: c, offset: start
                });
                }
            };

            self.tokens.push(kind);
        }

        Ok(self.tokens)
    }
    

    /// Indicates whether the lexer position has reached the end of the byte
    /// stream. We continue to loop the lexer routine until this condition has
    /// been reached.
    fn at_end(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    /// Advance the position of the lexer by one. Return the byte at the position
    /// of the lexer before it is advanced.
    fn advance(&mut self) -> u8 {
        let b = self.peek();
        self.pos += 1;
        b
    }

    /// Peek at the next byte in the lexer and return a copy of it. 
    /// If there is no such byte, return a 0.
    fn peek(&self) -> u8 {
        self.bytes.get(self.pos).copied().unwrap_or(0)
    }
    
    /// Consume the byte and advance if bytes match. Otnerwise, state is
    /// unmodified.
    fn consume_if(&mut self, b: u8) -> bool {
        match self.peek() == b {
            true => { self.pos += 1; true },
            false => false
        }
    }

    fn advance_past_comment(&self) {
        todo!()
    }

    fn lex_global_sigil(&self) -> TokenKind {
        todo!()
    }

    fn lex_local_sigil(&self) -> TokenKind {
        todo!()
    }

    /// Handle certain keywords and instructions.
    fn lex_word(&mut self, start: usize) -> Result<TokenKind, LexError> {
        while !self.at_end() {
            let c = self.peek();

            if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'$' | b'-') {
                self.advance();
            } else {
                break;
            }
        }

        let word = &self.src[start..self.pos];

        match word {
            "define" => Ok(TokenKind::Define),
            "declare" => Ok(TokenKind::Declare),
            "ret" => Ok(TokenKind::Ret),
            "void" => Ok(TokenKind::Void),

            "add" => Ok(TokenKind::Add),
            "sub" => Ok(TokenKind::Sub),
            "mul" => Ok(TokenKind::Mul),
            "shl" => Ok(TokenKind::Shl),
            "udiv" => Ok(TokenKind::Udiv),
            "sdiv" => Ok(TokenKind::Sdiv),
            "lshr" => Ok(TokenKind::Lshr),
            "ashr" => Ok(TokenKind::Ashr),
            "urem" => Ok(TokenKind::Urem),
            "srem" => Ok(TokenKind::Srem),

            "and" => Ok(TokenKind::And),
            "or" => Ok(TokenKind::Or),

            _ => Err(LexError::UnknownWord {
                word: word.to_owned(), offset: start
            }),
        }
    }

    fn lex_number(&self, start: usize) -> TokenKind {
        todo!()
    }

}



/// List of all possible language tokens. This is a superset of the list of
/// all possible instructions, as each instruction name is a keyword.
pub enum TokenKind {
// Instructions
// (wrap flag)
    Add,
    Sub,
    Mul,
    Div,
    Shl,
// (exact)
    Udiv,
    Sdiv,
    Lshr,
    Ashr,
// (default)
    Urem,
    Srem,
    And,
// (disjoint)
    Or,

// (parentheses)
    Lsqr,
    Rsqr,
    Lbrace,
    Rbrace,
    Lparen,
    Rparen,
    Less,
    Greater,

// (symbols)
    Equal,
    Comma,
    Star,
    Colon,
    Bar,
    Dots,
    Bang,

// (keywords)
    Define,
    Declare,
    Ret,
    Void

}
