//! Content fingerprints: stable dedup hashes for messages.
//! MASTER rule, probed live Dec 4 2026: a fingerprint is a stable hash
//! recorded BEFORE a send, never after. Never send or log the same
//! fingerprint twice. The fingerprint is SHA-256 over chat id, role, and
//! body, hex encoded. Two identical messages in the same chat produce the
//! same fingerprint, so a retry or a double submit is caught before any
//! LLM request is dispatched.

use sha2::{Digest, Sha256};

/// Compute the fingerprint for a message that is about to be sent.
pub fn fingerprint(chat_id: &str, role: &str, body: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(chat_id.as_bytes());
    hasher.update(b"\n");
    hasher.update(role.as_bytes());
    hasher.update(b"\n");
    hasher.update(body.as_bytes());
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_input_same_fingerprint() {
        assert_eq!(
            fingerprint("chat-1", "user", "hello"),
            fingerprint("chat-1", "user", "hello")
        );
    }

    #[test]
    fn different_chat_different_fingerprint() {
        assert_ne!(
            fingerprint("chat-1", "user", "hello"),
            fingerprint("chat-2", "user", "hello")
        );
    }

    #[test]
    fn different_body_different_fingerprint() {
        assert_ne!(
            fingerprint("chat-1", "user", "hello"),
            fingerprint("chat-1", "user", "goodbye")
        );
    }
}
