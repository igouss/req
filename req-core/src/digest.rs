//! The statement digest: a short fingerprint of what a requirement or criterion says.
//!
//! An id is stable by construction, so it cannot show that the words it names have changed.
//! The digest can: it is a function of the statement alone, so a reworded statement moves one
//! token in the projection and nothing else does. It is evidence for a reviewer and for the
//! tool that reads bindings; `req` itself never gates on it.
//!
//! The rule is small enough to recompute anywhere: collapse every run of whitespace to one
//! space, trim both ends, take SHA-256 of the UTF-8 bytes, and keep the first eight bytes as
//! sixteen lowercase hex characters. Re-wrapping a line therefore moves nothing.
//!
//! See `docs/adr/0002-statement-digest.md`.

use sha2::{Digest as _, Sha256};

/// How many leading bytes of the hash the digest keeps. Eight bytes is sixteen hex characters:
/// the digest only has to differ between two wordings of one statement, never to be unique
/// across a corpus.
const KEPT_BYTES: usize = 8;

/// The fingerprint of one statement, as the projection writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Digest(String);

/// `statement` with every run of whitespace collapsed to one space and both ends trimmed.
fn normalised(statement: &str) -> String {
    statement.split_whitespace().collect::<Vec<&str>>().join(" ")
}

impl Digest {
    /// The digest of `statement`.
    pub(crate) fn of(statement: &str) -> Self {
        let hash: sha2::digest::Output<Sha256> = Sha256::digest(normalised(statement).as_bytes());
        let hex: String = hash
            .iter()
            .take(KEPT_BYTES)
            .flat_map(|byte: &u8| [byte >> 4, byte & 0x0f])
            .filter_map(|nibble: u8| char::from_digit(u32::from(nibble), 16))
            .collect();
        Self(hex)
    }
}

impl std::fmt::Display for Digest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::{normalised, Digest};

    /// The digest is the published rule and nothing else: the first eight bytes of SHA-256,
    /// in lowercase hex. The expected values are the standard SHA-256 test vectors, so a
    /// consumer written in another language can pin the same ones.
    #[test]
    fn the_digest_is_the_leading_bytes_of_sha_256() {
        // zero: the empty statement.
        assert_eq!(Digest::of("").to_string(), "e3b0c44298fc1c14");
        // one: a single word.
        assert_eq!(Digest::of("abc").to_string(), "ba7816bf8f01cfea");
        // many: several words.
        assert_eq!(
            Digest::of("The quick brown fox jumps over the lazy dog").to_string(),
            "d7a8fbb307d78094"
        );
    }

    /// Whitespace is layout, not meaning: a re-wrapped statement keeps its digest.
    #[test]
    fn whitespace_runs_collapse_to_one_space() {
        // zero: nothing but whitespace is the empty statement.
        assert_eq!(normalised(" \n\t "), "");
        // one: a single word loses its surroundings.
        assert_eq!(normalised("  rejected\n"), "rejected");
        // many: a wrapped line reads as one.
        assert_eq!(normalised("is\n  rejected,\tnaming  it"), "is rejected, naming it");
    }

    /// A different word is a different digest. This is the whole reason the column exists.
    #[test]
    fn a_reworded_statement_has_a_different_digest() {
        // one: a single word changed.
        assert_ne!(
            Digest::of("An order with zero line items is rejected."),
            Digest::of("An order with zero line items is accepted.")
        );
        // many: the same words re-wrapped are the same statement.
        assert_eq!(
            Digest::of("An order with zero line items is rejected."),
            Digest::of("An order with zero\n  line items is rejected.")
        );
    }
}
