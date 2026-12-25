/// Lexing error type. While lexing, we either encounter an unknown word (token
/// in an inappropriate place), or an unexpected byte.
#[derive(Debug, thiserror::Error)]
pub enum LexError {
    #[error("Unrecognized word {word:?} at byte {offset}")]
    UnknownWord { word: String, offset: usize },
    #[error("Unexpected byte 0x{byte:02x} at byte {offset}")]
    UnexpectedByte { byte: u8, offset: usize },
    #[error("Invalid identifier at byte {offset}: {message}")]
    InvalidIdentifier {
        offset: usize,
        message: &'static str,
    },
    #[error("Invalid number at byte {offset}: {message}")]
    InvalidNumber {
        offset: usize,
        message: &'static str,
    },
}

/// Our lexer for LLVM IR. The source string is stored in src and we create a
/// slice so that we can iterate over the bytes our string contains. We push
/// tokens onto the lexer once we are done.
pub struct Lexer<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    pub tokens: Vec<TokenKind>,
}

/// Names for local and global variables (registers) or symbols.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Identifier {
    Named(String),
    Numbered(u64),
}

impl<'a> Lexer<'a> {
    /// Constructor.
    pub fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            tokens: Vec::new(),
        }
    }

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

                b'@' => self.lex_global_sigil(start)?,
                b'%' => self.lex_local_sigil(start)?,

                b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.lex_word(start)?,

                b'0'..=b'9' | b'-' => self.lex_number(start)?,

                b'(' => TokenKind::Lparen,
                b')' => TokenKind::Rparen,
                b'{' => TokenKind::Lbrace,
                b'}' => TokenKind::Rbrace,
                b'[' => TokenKind::Lsqr,
                b']' => TokenKind::Rsqr,
                b'=' => TokenKind::Equal,
                b',' => TokenKind::Comma,
                b':' => TokenKind::Colon,

                _ => {
                    return Err(LexError::UnexpectedByte {
                        byte: c,
                        offset: start,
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
    fn _consume_if(&mut self, b: u8) -> bool {
        match self.peek() == b {
            true => {
                self.pos += 1;
                true
            }
            false => false,
        }
    }

    fn advance_past_comment(&mut self) {
        while !self.at_end() {
            match self.peek() {
                b'\n' | b'\r' => break,
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn lex_global_sigil(&mut self, start: usize) -> Result<TokenKind, LexError> {
        let identifier = self.lex_identifier(start)?;
        Ok(TokenKind::Global(identifier))
    }

    fn lex_local_sigil(&mut self, start: usize) -> Result<TokenKind, LexError> {
        let identifier = self.lex_identifier(start)?;
        Ok(TokenKind::Local(identifier))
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

        if self.peek() == b':' {
            return Ok(TokenKind::LabelName(word.to_owned()));
        }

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
            "icmp" => Ok(TokenKind::ICmp),

            "eq" => Ok(TokenKind::Eq),
            "ne" => Ok(TokenKind::Ne),
            "ugt" => Ok(TokenKind::UGT),
            "uge" => Ok(TokenKind::UGE),
            "ult" => Ok(TokenKind::ULT),
            "ule" => Ok(TokenKind::ULE),
            "sgt" => Ok(TokenKind::SGT),
            "sge" => Ok(TokenKind::SGE),
            "slt" => Ok(TokenKind::SLT),
            "sle" => Ok(TokenKind::SLE),

            "and" => Ok(TokenKind::And),
            "or" => Ok(TokenKind::Or),
            "xor" => Ok(TokenKind::Xor),

            "nuw" => Ok(TokenKind::Nuw),
            "nsw" => Ok(TokenKind::Nsw),
            "exact" => Ok(TokenKind::Exact),
            "disjoint" => Ok(TokenKind::Disjoint),
            "samesign" => Ok(TokenKind::SameSign),

            "br" => Ok(TokenKind::Br),
            "label" => Ok(TokenKind::Label),
            "ptr" => Ok(TokenKind::Ptr),
            "phi" => Ok(TokenKind::Phi),
            "load" => Ok(TokenKind::Load),
            "store" => Ok(TokenKind::Store),
            "call" => Ok(TokenKind::Call),
            "volatile" => Ok(TokenKind::Volatile),
            "align" => Ok(TokenKind::Align),

            _ => {
                // integer types
                if let Some(res) = Self::lex_type_width(word, 'i', start) {
                    return res.map(TokenKind::IntType);
                }
                Err(LexError::UnknownWord {
                    word: word.to_owned(),
                    offset: start,
                })
            }
        }
    }

    /// Lex numbers. We reject strings such as "123abc".
    fn lex_number(&mut self, start: usize) -> Result<TokenKind, LexError> {
        if self.bytes[start] == b'-' && !self.peek().is_ascii_digit() {
            return Err(LexError::InvalidNumber {
                offset: start,
                message: "Expected a digit after '-'",
            });
        }

        while !self.at_end() && self.peek().is_ascii_digit() {
            self.advance();
        }

        let next = self.peek();

        if next.is_ascii_alphabetic() || matches!(next, b'.' | b'_' | b'$') {
            return Err(LexError::InvalidNumber {
                offset: start,
                message: "Only decimal integer literals are supported.",
            });
        }

        let spelling = &self.src[start..self.pos];
        Ok(TokenKind::IntegerLiteral(spelling.to_owned()))
    }

    /// An identifier is the _name_ of a register, such as %1, %2, etc.
    /// or the name of a function: define @main.
    fn lex_identifier(&mut self, start: usize) -> Result<Identifier, LexError> {
        let name_start = self.pos;

        if self.peek() == b'"' {
            return Err(LexError::InvalidIdentifier {
                offset: start,
                message: "Quoted identifiers are currently not supported.",
            });
        }

        while !self.at_end() {
            let char = self.peek();

            if char.is_ascii_alphanumeric() || matches!(char, b'-' | b'$' | b'.' | b'_') {
                self.advance();
            } else {
                break;
            }
        }

        let name = &self.src[name_start..self.pos];

        if name.is_empty() {
            return Err(LexError::InvalidIdentifier {
                offset: start,
                message: "Expected a name or number after the sigil.",
            });
        }

        if name.as_bytes()[0].is_ascii_digit() {
            if !name.bytes().all(|b| b.is_ascii_digit()) {
                return Err(LexError::InvalidIdentifier {
                    offset: start,
                    message: "A numbered identifier must contain only digits.",
                });
            }

            let number = name
                .parse::<u64>()
                .map_err(|_| LexError::InvalidIdentifier {
                    offset: start,
                    message: "Identifier number exceeds u64 range.",
                })?;

            Ok(Identifier::Numbered(number))
        } else {
            Ok(Identifier::Named(name.to_owned()))
        }
    }

    fn lex_type_width(word: &str, prefix: char, offset: usize) -> Option<Result<u32, LexError>> {
        let digits = word.strip_prefix(prefix)?;
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Some(digits.parse::<u32>().map_err(|_| LexError::InvalidNumber {
            offset,
            message: "Type width exceeds u32 range.",
        }))
    }
}

/// List of all possible language tokens.
#[derive(Debug, PartialEq)]
pub enum TokenKind {
    // --- Binary arithmetic operations (TOKEN + INSTRUCTION) ---
    Add,  // flags: nuw, nsw
    Sub,  // flags: nuw, nsw
    Mul,  // flags: nuw, nsw
    Udiv, // flag: exact
    Sdiv, // flag: exact
    Urem, // unflagged
    Srem, // unflagged

    // --- Binary bitwise logic & shift opcodes (TOKEN + INSTRUCTION) ---
    Shl,  // flags: nuw, nsw
    Lshr, // flag: exact
    Ashr, // flag: exact
    And,  // unflagged
    Or,   // flag: disjoint
    Xor,  // unflagged

    // --- Delimiters (TOKEN) ---
    Lsqr,
    Rsqr,
    Lbrace,
    Rbrace,
    Lparen,
    Rparen,
    Less,
    Greater,

    // --- Punctuation (TOKEN) ---
    Equal,
    Comma,
    Star,
    Colon,
    Bar,
    Dots,
    Bang,

    // --- Instruction Modifiers (TOKEN) ---
    Nuw,
    Nsw,
    Exact,
    Disjoint,

    // --- Keywords for modules and linkage (TOKEN) ---
    Define,
    Declare,

    // --- Terminators and CFG Keywords  (TOKEN + TERMINATOR?) ---
    Ret,
    Br,    // Token + Terminator
    Label, // Token

    // --- (TOKEN and TYPE) Keywords for types  ---
    Void,
    IntType(u32),
    Ptr,

    ICmp,

    Eq,
    Ne,
    UGT,
    UGE,
    ULT,
    ULE,
    SGT,
    SGE,
    SLT,
    SLE,
    SameSign,

    Phi,
    Load,
    Store,
    Call,
    Volatile,
    Align,

    // --- (TOKEN) Identifiers and Literals ---
    Global(Identifier),
    Local(Identifier),
    IntegerLiteral(String),
    LabelName(String),
}
