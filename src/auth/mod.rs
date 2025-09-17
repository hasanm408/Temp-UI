use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub user_id: String,
    pub plan_type: PlanType,
    pub is_active: bool,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub wipes_remaining: Option<u32>, // None for unlimited
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlanType {
    Basic,
    Pro,
    Enterprise,
}

pub struct SubscriptionManager {
    subscriptions: Vec<Subscription>,
}

impl SubscriptionManager {
    pub fn new() -> Self {
        Self {
            subscriptions: Vec::new(),
        }
    }

    pub fn validate_subscription(&self, user_id: &str) -> Option<&Subscription> {
        self.subscriptions
            .iter()
            .find(|sub| sub.user_id == user_id && sub.is_active)
    }

    pub fn can_perform_wipe(&self, user_id: &str) -> bool {
        if let Some(subscription) = self.validate_subscription(user_id) {
            match subscription.wipes_remaining {
                Some(remaining) => remaining > 0,
                None => true, // Unlimited
            }
        } else {
            false
        }
    }

    pub fn consume_wipe(&mut self, user_id: &str) -> bool {
        if let Some(subscription) = self.subscriptions
            .iter_mut()
            .find(|sub| sub.user_id == user_id && sub.is_active) {

            match subscription.wipes_remaining {
                Some(0) => false, // No wipes remaining
                Some(remaining) => {
                    // This covers *all other* values of u32, including > 0
                    subscription.wipes_remaining = Some(remaining - 1);
                    true
                }
                None => true, // Unlimited
            }


        } else {
            false
        }
    }

    // Mock function for demo - adds a subscription for any user
    pub fn add_demo_subscription(&mut self, user_id: String) {
        let subscription = Subscription {
            user_id,
            plan_type: PlanType::Pro,
            is_active: true,
            expires_at: chrono::Utc::now() + chrono::Duration::days(30),
            wipes_remaining: None, // Unlimited for demo
        };
        self.subscriptions.push(subscription);
    }
}
