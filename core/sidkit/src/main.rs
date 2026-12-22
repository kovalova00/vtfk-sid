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

trait DataSource {
    fn fetch(&self) -> String;
}

struct TechnovaServer;

impl DataSource for TechnovaServer {
    fn fetch(&self) -> String {
        std::env::var("TECHNOVA_SEED").unwrap_or_else(|_| "unknown".to_string())
    }
}

fn generate_key_from_source(source: &dyn DataSource) -> String {
    generate_key(&source.fetch())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockSource;

    impl DataSource for MockSource {
        fn fetch(&self) -> String {
            "mock-seed-0xC1D".to_string()
        }
    }

    struct EmptyMockSource;

    impl DataSource for EmptyMockSource {
        fn fetch(&self) -> String {
            String::new()
        }
    }

    #[test]
    fn generate_key_is_deterministic() {
        let a = generate_key("techno-b7-alpha");
        let b = generate_key("techno-b7-alpha");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn generate_key_from_source_uses_mock_not_real_server() {
        let mock = MockSource;
        let key = generate_key_from_source(&mock);
        assert_eq!(key, generate_key("mock-seed-0xC1D"));
    }

    #[test]
    fn generate_key_from_source_handles_empty_response() {
        let empty = EmptyMockSource;
        let key = generate_key_from_source(&empty);
        assert_eq!(key, generate_key(""));
        assert_eq!(key.len(), 64);
    }
}