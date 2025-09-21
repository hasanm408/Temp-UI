use std::collections::HashMap;

pub struct SubscriptionManager {
    valid_keys: HashMap<String, String>,
}

impl SubscriptionManager {
    pub fn new() -> Self {
        let mut valid_keys = HashMap::new();
        // Demo subscription keys
        valid_keys.insert("DEMO-KEY-123".to_string(), "Demo User".to_string());
        valid_keys.insert("PRO-KEY-456".to_string(), "Pro User".to_string());

        Self { valid_keys }
    }

    pub fn validate_subscription(&self, key: &str) -> Option<String> {
        self.valid_keys.get(key).cloned()
    }
}