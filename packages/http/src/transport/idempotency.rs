pub fn make_idempotency_key(outbox_id: &str, op: &str) -> String {
    let key = format!("{outbox_id}:{op}");
    key.chars().take(255).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_to_255_chars() {
        let long = "x".repeat(300);
        assert_eq!(make_idempotency_key(&long, "op").len(), 255);
    }
}