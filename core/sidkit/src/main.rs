use sha2::{Digest, Sha256};

fn generate_key(seed: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(seed.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let key = generate_key("твій_сід");
    println!("Ключ відмички: {key}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_key_is_deterministic() {
        let a = generate_key("techno-b7-alpha");
        let b = generate_key("techno-b7-alpha");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
    }
}