use crate::dict::{Con, ConSpec, Final, Sym, Syntax, Vowel, is_apostrophe, is_tibetan_block};
use crate::ewts_warning::EwtsWarnings;
use crate::util::unicode_escape;
use std::{char, ops::Range};

#[cfg_attr(test, derive(Debug))]
#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum Token {
    Con(Con),
    Vowel(Vowel),
    Sym(Sym),
    Final(Final),
    ConSpec(ConSpec),
    // Payloads live in `TokenizeResult::non_tibetan_str_ranges` / `non_tibetan_chars`,
    // in the same order as these tokens; the converter consumes them sequentially.
    NonTibetanStr,
    NonTibetanChar,
    OtherAscii(u8),
}

impl Token {
    pub(crate) fn get_con(self) -> Option<Con> {
        match self {
            Token::Con(c) => Some(c),
            _ => None,
        }
    }
}

#[derive(PartialEq, Eq)]
pub(crate) enum TokenType {
    Con,
    Vowel,
    Plus,
    Dot,
    Other,
}

pub(crate) struct EwtsToUnicodeTokenizer<'a> {
    src: &'a str,
    ind: usize,
    result: TokenizeResult,
}

impl EwtsToUnicodeTokenizer<'_> {
    pub(crate) fn tokenize(src: &str) -> TokenizeResult {
        Self::new(src).run(None)
    }

    // The byte offset of each token; tokenizes again, for warnings only.
    pub(crate) fn token_starts(src: &str) -> Vec<usize> {
        let mut starts = Vec::new();
        Self::new(src).run(Some(&mut starts));
        starts
    }

    fn new(src: &str) -> EwtsToUnicodeTokenizer<'_> {
        EwtsToUnicodeTokenizer {
            src,
            ind: 0,
            result: TokenizeResult::new(src.len()),
        }
    }

    fn run(mut self, mut starts: Option<&mut Vec<usize>>) -> TokenizeResult {
        while self.is_in_bounds() {
            let (tkn, len) = self.find_next();
            if let Some(starts) = starts.as_deref_mut() {
                starts.push(self.ind);
            }
            self.result.tokens.push(tkn);
            self.ind += len;
        }

        self.result
    }

    fn is_in_bounds(&self) -> bool {
        self.ind < self.src.len()
    }

    fn find_next(&mut self) -> (Token, usize) {
        let curr_char = self.src.as_bytes()[self.ind];
        let mut node = child(0, curr_char);
        if node != 0 {
            let mut i = 1;
            let mut last_valid: Option<(Token, usize)> = None;

            while node != 0 {
                if let Some(t) = TRIE[node as usize].token {
                    last_valid = Some((t, i));
                }
                if self.ind + i == self.src.len() {
                    break;
                }
                node = child(node, self.src.as_bytes()[self.ind + i]);
                i += 1;
            }

            last_valid.unwrap_or((Token::OtherAscii(curr_char), 1))
        } else if curr_char == Syntax::Escape.get() {
            self.get_non_tibetan_char()
        } else if curr_char == Syntax::NonTibetanStart.get() {
            self.get_non_tibetan_str()
        } else if !curr_char.is_ascii() {
            self.get_non_ascii_run()
        } else {
            (Token::OtherAscii(curr_char), 1)
        }
    }

    // EWTS rule 9: "[...]" nests, and escapes work inside it (the converter unescapes the text).
    fn get_non_tibetan_str(&mut self) -> (Token, usize) {
        let bytes = self.src.as_bytes();
        let start = self.ind + 1;
        let mut i = start;
        let mut depth = 1;
        while i < bytes.len() {
            match bytes[i] {
                b if b == Syntax::Escape.get() => {
                    // The escaped char may be multi-byte; its other bytes are never brackets or a backslash.
                    i += 1;
                }
                b if b == Syntax::NonTibetanStart.get() => depth += 1,
                b if b == Syntax::NonTibetanEnd.get() => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        let end = i.min(bytes.len());
        let len = (end + 1).min(bytes.len()) - self.ind;
        self.result.warnings.check_bracket(self.result.tokens.len(), depth);
        self.result.non_tibetan_str_ranges.push(start..end);
        (Token::NonTibetanStr, len)
    }

    // A typographic apostrophe is a "'"; other non-ASCII text up to the next ASCII char or apostrophe is kept as is.
    fn get_non_ascii_run(&mut self) -> (Token, usize) {
        let rest = &self.src[self.ind..];
        if let Some(c) = rest.chars().next()
            && is_apostrophe(c)
        {
            return (Token::Con(Con::A), c.len_utf8());
        }
        let token = self.result.tokens.len();
        let mut len = rest.len();
        for (i, c) in rest.char_indices() {
            if is_tibetan_block(c) {
                continue;
            }
            if c.is_ascii() || is_apostrophe(c) {
                len = i;
                break;
            }
            self.result.warnings.check_non_ascii(token, i, c);
        }

        self.result.non_tibetan_str_ranges.push(Range {
            start: self.ind,
            end: self.ind + len,
        });

        (Token::NonTibetanStr, len)
    }

    fn get_non_tibetan_char(&mut self) -> (Token, usize) {
        if self.ind + 1 >= self.src.len() {
            return (Token::OtherAscii(self.src.as_bytes()[self.ind]), 1);
        }

        let rest = &self.src.as_bytes()[self.ind + 1..];

        if let Some((ch, len)) = unicode_escape(rest) {
            self.result.non_tibetan_chars.push(ch);
            (Token::NonTibetanChar, 1 + len)
        } else if Syntax::is_unicode_escape_start(rest[0] as char) {
            (Token::OtherAscii(self.src.as_bytes()[self.ind]), 1)
        } else {
            let ch = self.src[self.ind + 1..]
                .chars()
                .next()
                .unwrap_or(char::REPLACEMENT_CHARACTER);
            self.result.non_tibetan_chars.push(ch);
            (Token::NonTibetanChar, 1 + ch.len_utf8())
        }
    }
}

pub(crate) struct TokenizeResult {
    pub(crate) tokens: Vec<Token>,
    pub(crate) non_tibetan_str_ranges: Vec<Range<usize>>,
    pub(crate) non_tibetan_chars: Vec<char>,
    pub(crate) warnings: EwtsWarnings,
}

impl TokenizeResult {
    fn new(tokens_capacity: usize) -> Self {
        TokenizeResult {
            tokens: Vec::with_capacity(tokens_capacity),
            non_tibetan_str_ranges: Vec::with_capacity(3),
            non_tibetan_chars: Vec::with_capacity(3),
            warnings: EwtsWarnings::default(),
        }
    }
}

// Trie of EWTS tokens, built at compile time from the dictionary. Node 0 is the root; 0 in `next` means no child.
static TRIE: [TrieNode; TRIE_LEN] = build_trie::<TRIE_LEN>().0;

// The first build only counts the nodes.
const TRIE_LEN: usize = build_trie::<512>().1;
const _: () = assert!(TRIE_LEN <= u16::MAX as usize, "trie node indexes are u16");

#[derive(Clone, Copy)]
struct TrieNode {
    token: Option<Token>,
    next: [u16; 128],
}

impl TrieNode {
    const EMPTY: TrieNode = TrieNode {
        token: None,
        next: [0; 128],
    };
}

#[inline]
fn child(node: u16, byte: u8) -> u16 {
    if byte < 128 {
        TRIE[node as usize].next[byte as usize]
    } else {
        0
    }
}

// Later entries win for the same string.
const fn build_trie<const N: usize>() -> ([TrieNode; N], usize) {
    let mut nodes = [TrieNode::EMPTY; N];
    let mut len = 1;

    let cons = Con::list();
    let mut i = 0;
    while i < cons.len() {
        insert(&mut nodes, &mut len, cons[i].get().0, Token::Con(cons[i]));
        i += 1;
    }
    let vowels = Vowel::list();
    let mut i = 0;
    while i < vowels.len() {
        insert(&mut nodes, &mut len, vowels[i].get().0, Token::Vowel(vowels[i]));
        i += 1;
    }
    let syms = Sym::list();
    let mut i = 0;
    while i < syms.len() {
        insert(&mut nodes, &mut len, syms[i].get().0, Token::Sym(syms[i]));
        i += 1;
    }
    let finals = Final::list();
    let mut i = 0;
    while i < finals.len() {
        insert(&mut nodes, &mut len, finals[i].get().0, Token::Final(finals[i]));
        i += 1;
    }
    let con_specs = ConSpec::list();
    let mut i = 0;
    while i < con_specs.len() {
        insert(&mut nodes, &mut len, con_specs[i].get().0, Token::ConSpec(con_specs[i]));
        i += 1;
    }

    (nodes, len)
}

// `len < N`, and `N` is at most `TRIE_LEN` or 512, both checked to fit u16.
#[allow(clippy::cast_possible_truncation)]
const fn insert<const N: usize>(nodes: &mut [TrieNode; N], len: &mut usize, ewts: &str, token: Token) {
    let bytes = ewts.as_bytes();
    let mut node = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i] as usize;
        let mut next = nodes[node].next[b];
        if next == 0 {
            assert!(*len < N);
            next = *len as u16;
            *len += 1;
            nodes[node].next[b] = next;
        }
        node = next as usize;
        i += 1;
    }
    nodes[node].token = Some(token);
}

/////
/////
/////
/////
/////
#[cfg(test)]
mod tests {
    use super::*;

    static TST_DATA: &[(&str, &[Token])] = &[
        ("dz+h", &[Token::Con(Con::DzPlusH)]),
        (
            "dz+gh",
            &[Token::Con(Con::Dz), Token::ConSpec(ConSpec::Plus), Token::Con(Con::Gh)],
        ),
        ("yry", &[Token::Con(Con::Y), Token::Con(Con::R), Token::Con(Con::Y)]),
        (
            "rnga",
            &[Token::Con(Con::R), Token::Con(Con::Ng), Token::Con(Con::AChen)],
        ),
        (
            "kg g+h dz+h brgyas-thh-T",
            &[
                Token::Con(Con::K),
                Token::Con(Con::G),
                Token::Sym(Sym::Space),
                Token::Con(Con::GPlusH),
                Token::Sym(Sym::Space),
                Token::Con(Con::DzPlusH),
                Token::Sym(Sym::Space),
                Token::Con(Con::B),
                Token::Con(Con::R),
                Token::Con(Con::G),
                Token::Con(Con::Y),
                Token::Con(Con::AChen),
                Token::Con(Con::S),
                Token::Con(Con::MinusTh),
                Token::Con(Con::H),
                Token::OtherAscii(45),
                Token::Con(Con::TBig),
            ],
        ),
        (
            "*///|",
            &[
                Token::Sym(Sym::Asterisk),
                Token::Sym(Sym::TwoSlashes),
                Token::Sym(Sym::Slash),
                Token::Sym(Sym::Bar),
            ],
        ),
    ];

    #[test]
    fn etu_tokenizer_test() {
        for td in TST_DATA {
            let result = EwtsToUnicodeTokenizer::tokenize(td.0);
            assert_eq!(result.tokens, td.1);
        }
    }

    #[test]
    fn etu_tokenizer_non_tibetan_test() {
        let data = [
            (
                "k [alphabet]h ",
                &[
                    Token::Con(Con::K),
                    Token::Sym(Sym::Space),
                    Token::NonTibetanStr,
                    Token::Con(Con::H),
                    Token::Sym(Sym::Space),
                ] as &[Token],
            ),
            ("k[not_finished", &[Token::Con(Con::K), Token::NonTibetanStr]),
            ("\\u0f40", &[Token::NonTibetanChar]),
            (
                "\\u0f4",
                &[
                    Token::OtherAscii(92),
                    Token::Vowel(Vowel::U),
                    Token::Sym(Sym::Zero),
                    Token::Con(Con::F),
                    Token::Sym(Sym::Four),
                ],
            ),
        ];

        for td in &data {
            let result = EwtsToUnicodeTokenizer::tokenize(td.0);
            assert_eq!(result.tokens, td.1);
        }
    }
}
