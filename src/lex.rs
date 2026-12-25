//! Lexing LLVM IR.
use crate::instructions::{BinOp, Cond};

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

    /// Consume the byte and advance if bytes match. Otherwise, state is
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
            // ===---- FUNCTIONS ----===
            "define" => Ok(TokenKind::Define),
            "declare" => Ok(TokenKind::Declare),

            // ===---- TERMINATOR INSTRUCTIONS ----===
            "ret" => Ok(TokenKind::Ret),
            "br" => Ok(TokenKind::Br),

            // ===---- BINARY OPERATIONS ----===
            "add" => Ok(TokenKind::BinOp(BinOp::Add)),
            "sub" => Ok(TokenKind::BinOp(BinOp::Sub)),
            "mul" => Ok(TokenKind::BinOp(BinOp::Mul)),
            "udiv" => Ok(TokenKind::BinOp(BinOp::Udiv)),
            "sdiv" => Ok(TokenKind::BinOp(BinOp::Sdiv)),
            "urem" => Ok(TokenKind::BinOp(BinOp::Urem)),
            "srem" => Ok(TokenKind::BinOp(BinOp::Srem)),

            // ===---- BITWISE BINARY OPERATIONS ----===
            "shl" => Ok(TokenKind::BinOp(BinOp::Shl)),
            "lshr" => Ok(TokenKind::BinOp(BinOp::Lshr)),
            "ashr" => Ok(TokenKind::BinOp(BinOp::Ashr)),
            "and" => Ok(TokenKind::BinOp(BinOp::And)),
            "or" => Ok(TokenKind::BinOp(BinOp::Or)),
            "xor" => Ok(TokenKind::BinOp(BinOp::Xor)),

            // ===---- BINARY INSTRUCTION MODIFIERS ----===
            "nuw" => Ok(TokenKind::Nuw),
            "nsw" => Ok(TokenKind::Nsw),
            "exact" => Ok(TokenKind::Exact),
            "disjoint" => Ok(TokenKind::Disjoint),

            // ===---- MEMORY ACCESS AND ADDRESSING OPERATIONS ----===
            "load" => Ok(TokenKind::Load),
            "store" => Ok(TokenKind::Store),
            "volatile" => Ok(TokenKind::Volatile),
            "align" => Ok(TokenKind::Align),

            // ===---- OTHER OPERATIONS ----===
            "icmp" => Ok(TokenKind::ICmp),
            "samesign" => Ok(TokenKind::SameSign),

            "eq" => Ok(TokenKind::Cond(Cond::Eq)),
            "ne" => Ok(TokenKind::Cond(Cond::Ne)),
            "ugt" => Ok(TokenKind::Cond(Cond::UGT)),
            "uge" => Ok(TokenKind::Cond(Cond::UGE)),
            "ult" => Ok(TokenKind::Cond(Cond::ULT)),
            "ule" => Ok(TokenKind::Cond(Cond::ULE)),
            "sgt" => Ok(TokenKind::Cond(Cond::SGT)),
            "sge" => Ok(TokenKind::Cond(Cond::SGE)),
            "slt" => Ok(TokenKind::Cond(Cond::SLT)),
            "sle" => Ok(TokenKind::Cond(Cond::SLE)),

            "phi" => Ok(TokenKind::Phi),
            "call" => Ok(TokenKind::Call),

            // ===---- TYPE SYSTEM ----===
            "void" => Ok(TokenKind::Void),
            "label" => Ok(TokenKind::Label),
            "ptr" => Ok(TokenKind::Ptr),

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
    /// Tokens corresponding to binary operations.
    BinOp(BinOp),
    /// Tokens corresponding to condition codes for instruction comparison.
    Cond(Cond),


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
