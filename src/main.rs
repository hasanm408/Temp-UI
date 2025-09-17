mod auth;
mod devices;
mod wiping;

use slint::{SharedString, Model, VecModel};
use std::time::Duration;
use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use chrono::{DateTime, Utc};

// Include the generated Slint code
slint::include_modules!();

// Enhanced user management
#[derive(Clone, Debug)]
pub struct UserData {
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub subscription_type: String,
    pub subscription_expires: DateTime<Utc>,
    pub devices_limit: i32,
    pub is_active: bool,
}

pub struct UserManager {
    users: HashMap<String, UserData>,
    subscription_keys: HashMap<String, (String, i32)>, // key -> (plan_type, device_limit)
}

impl UserManager {
    pub fn new() -> Self {
        let mut users = HashMap::new();
        let mut subscription_keys = HashMap::new();

        // Demo users
        users.insert("demo".to_string(), UserData {
            username: "demo".to_string(),
            email: "demo@cleanslate.com".to_string(),
            password_hash: "demo123".to_string(), // In real app, use proper hashing
            subscription_type: "Pro".to_string(),
            subscription_expires: Utc::now() + chrono::Duration::days(30),
            devices_limit: 10,
            is_active: true,
        });

        // Demo subscription keys
        subscription_keys.insert("TRIAL-2024".to_string(), ("Trial".to_string(), 3));
        subscription_keys.insert("PRO-KEY-123".to_string(), ("Pro".to_string(), 10));
        subscription_keys.insert("ENTERPRISE-456".to_string(), ("Enterprise".to_string(), 50));

        Self { users, subscription_keys }
    }

    pub fn authenticate(&self, username: &str, password: &str) -> Option<UserData> {
        if let Some(user) = self.users.get(username) {
            if user.password_hash == password && user.is_active {
                Some(user.clone())
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn register_user(&mut self, username: String, email: String, password: String, subscription_key: Option<String>) -> Result<UserData, String> {
        if self.users.contains_key(&username) {
            return Err("Username already exists".to_string());
        }

        if username.len() < 3 {
            return Err("Username must be at least 3 characters".to_string());
        }

        if password.len() < 6 {
            return Err("Password must be at least 6 characters".to_string());
        }

        let (subscription_type, devices_limit) = if let Some(key) = subscription_key {
            if let Some((plan, limit)) = self.subscription_keys.get(&key) {
                (plan.clone(), *limit)
            } else {
                ("Free".to_string(), 1)
            }
        } else {
            ("Free".to_string(), 1)
        };

        let user = UserData {
            username: username.clone(),
            email,
            password_hash: password, // In real app, use proper hashing
            subscription_type,
            subscription_expires: Utc::now() + chrono::Duration::days(30),
            devices_limit,
            is_active: true,
        };

        self.users.insert(username, user.clone());
        Ok(user)
    }
}

// Enhanced device detection
pub struct DeviceDetector;

impl DeviceDetector {
    pub fn detect_devices() -> Vec<Device> {
        // Simulate realistic device detection
        vec![
            Device {
                id: SharedString::from("DEV001"),
                name: SharedString::from("Samsung SSD 980 PRO"),
                type_: SharedString::from("SSD"),
                size: SharedString::from("1TB"),
                health: SharedString::from("Good"),
                temperature: SharedString::from("42°C"),
                selected: false,
                is_system: true,
            },
            Device {
                id: SharedString::from("DEV002"),
                name: SharedString::from("WD Black HDD"),
                type_: SharedString::from("HDD"),
                size: SharedString::from("2TB"),
                health: SharedString::from("Good"),
                temperature: SharedString::from("38°C"),
                selected: false,
                is_system: false,
            },
            Device {
                id: SharedString::from("DEV003"),
                name: SharedString::from("Kingston DataTraveler"),
                type_: SharedString::from("USB"),
                size: SharedString::from("64GB"),
                health: SharedString::from("Good"),
                temperature: SharedString::from("35°C"),
                selected: false,
                is_system: false,
            },
            Device {
                id: SharedString::from("DEV004"),
                name: SharedString::from("Seagate Backup Plus"),
                type_: SharedString::from("HDD"),
                size: SharedString::from("4TB"),
                health: SharedString::from("Warning"),
                temperature: SharedString::from("45°C"),
                selected: false,
                is_system: false,
            },
            Device {
                id: SharedString::from("DEV005"),
                name: SharedString::from("SanDisk Ultra SSD"),
                type_: SharedString::from("SSD"),
                size: SharedString::from("512GB"),
                health: SharedString::from("Good"),
                temperature: SharedString::from("40°C"),
                selected: false,
                is_system: false,
            },
        ]
    }

    pub fn filter_devices(devices: &[Device], query: &str, filter: &str) -> Vec<Device> {
        devices.iter()
            .filter(|device| {
                // Search filter
                let matches_search = if query.is_empty() {
                    true
                } else {
                    device.name.to_lowercase().contains(&query.to_lowercase()) ||
                        device.type_.to_lowercase().contains(&query.to_lowercase()) ||
                        device.id.to_lowercase().contains(&query.to_lowercase())
                };

                // Type filter
                let matches_filter = match filter {
                    "All" => true,
                    "System Only" => device.is_system,
                    filter_type => device.type_.as_str() == filter_type,
                };

                matches_search && matches_filter
            })
            .cloned()
            .collect()
    }
}

#[tokio::main]
async fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    // Wrap UserManager in Rc<RefCell<...>> so multiple closures can share and mutate it.
    let user_manager = Rc::new(RefCell::new(UserManager::new()));

    // Initialize with empty state
    let all_devices = DeviceDetector::detect_devices();
    let devices_model = std::rc::Rc::new(VecModel::from(all_devices.clone()));
    let filtered_devices_model = std::rc::Rc::new(VecModel::from(all_devices.clone()));

    ui.set_devices(devices_model.clone().into());
    ui.set_filtered_devices(filtered_devices_model.clone().into());

    // Login handler
    {
        let ui_weak = ui.as_weak();
        let um = user_manager.clone();
        ui.on_login(move |username, password| {
            let ui = ui_weak.unwrap();
            println!("🔐 Login attempt: {}", username);

            // Borrow immutably for authentication
            if let Some(user) = um.borrow().authenticate(username.as_str(), password.as_str()) {
                println!("✅ Login successful for user: {}", user.username);

                // Set user data
                ui.set_is_logged_in(true);
                ui.set_current_user(User {
                    username: SharedString::from(user.username.clone()),
                    email: SharedString::from(user.email.clone()),
                    subscription_type: SharedString::from(user.subscription_type.clone()),
                    subscription_expires: SharedString::from(user.subscription_expires.format("%Y-%m-%d").to_string()),
                    devices_limit: user.devices_limit,
                });
                ui.set_has_subscription(user.subscription_type != "Free");
                ui.set_login_error(SharedString::from(""));
            } else {
                println!("❌ Login failed for user: {}", username);
                ui.set_login_error(SharedString::from("Invalid username or password"));
            }
        });
    }

    // Signup handler
    {
        let ui_weak = ui.as_weak();
        let um = user_manager.clone();
        ui.on_signup(move |username, email, password| {
            let ui = ui_weak.unwrap();
            println!("📝 Signup attempt: {} ({})", username, email);

            // borrow_mut for registration (mutating the user store)
            match um.borrow_mut().register_user(
                username.to_string(),
                email.to_string(),
                password.to_string(),
                None
            ) {
                Ok(user) => {
                    println!("✅ Registration successful for user: {}", user.username);

                    // Auto-login after successful registration
                    ui.set_is_logged_in(true);
                    ui.set_current_user(User {
                        username: SharedString::from(user.username.clone()),
                        email: SharedString::from(user.email.clone()),
                        subscription_type: SharedString::from(user.subscription_type.clone()),
                        subscription_expires: SharedString::from(user.subscription_expires.format("%Y-%m-%d").to_string()),
                        devices_limit: user.devices_limit,
                    });
                    ui.set_has_subscription(user.subscription_type != "Free");
                    ui.set_show_signup(false);
                    ui.set_signup_error(SharedString::from(""));
                }
                Err(error) => {
                    println!("❌ Registration failed: {}", error);
                    ui.set_signup_error(SharedString::from(error));
                }
            }
        });
    }

    // Logout handler
    {
        let ui_weak = ui.as_weak();
        ui.on_logout(move || {
            let ui = ui_weak.unwrap();
            println!("🚪 User logged out");

            ui.set_is_logged_in(false);
            ui.set_show_devices(false);
            ui.set_show_wiping(false);
            ui.set_show_settings(false);
            ui.set_show_signup(false);
            ui.set_login_error(SharedString::from(""));
            ui.set_signup_error(SharedString::from(""));
        });
    }

    // Load devices handler
    {
        let ui_weak = ui.as_weak();
        let devices_clone = devices_model.clone();
        let filtered_clone = filtered_devices_model.clone();
        ui.on_load_devices(move || {
            let _ui = ui_weak.unwrap();
            println!("🔄 Loading devices...");

            let fresh_devices = DeviceDetector::detect_devices();
            devices_clone.set_vec(fresh_devices.clone());
            filtered_clone.set_vec(fresh_devices);
        });
    }

    // Refresh devices handler
    {
        let ui_weak = ui.as_weak();
        let devices_clone = devices_model.clone();
        let filtered_clone = filtered_devices_model.clone();
        ui.on_refresh_devices(move || {
            let _ui = ui_weak.unwrap();
            println!("🔄 Refreshing device list...");

            // Simulate device refresh with slight changes
            let mut fresh_devices = DeviceDetector::detect_devices();

            // Add some variation to simulate real device detection
            if fresh_devices.len() > 3 {
                fresh_devices[3].temperature = SharedString::from("47°C");
                if fresh_devices[3].temperature.as_str() == "47°C" {
                    fresh_devices[3].health = SharedString::from("Warning");
                }
            }

            devices_clone.set_vec(fresh_devices.clone());
            filtered_clone.set_vec(fresh_devices);
        });
    }

    // Device selection handler
    {
        let devices_clone = devices_model.clone();
        let filtered_clone = filtered_devices_model.clone();
        let ui_weak = ui.as_weak();
        ui.on_device_selected(move |index, selected| {
            let _ui = ui_weak.unwrap();

            // Update in both models
            if let Some(mut device) = filtered_clone.row_data(index as usize) {
                device.selected = selected;
                filtered_clone.set_row_data(index as usize, device.clone());

                // Find and update in main devices model too
                for i in 0..devices_clone.row_count() {
                    if let Some(main_device) = devices_clone.row_data(i) {
                        if main_device.id == device.id {
                            devices_clone.set_row_data(i, device.clone());
                            break;
                        }
                    }
                }

                println!("📱 Device {} selection changed: {}", device.name, selected);
            }
        });
    }

    // Search devices handler
    {
        let devices_clone = devices_model.clone();
        let filtered_clone = filtered_devices_model.clone();
        let ui_weak = ui.as_weak();
        ui.on_search_devices(move |query| {
            let ui = ui_weak.unwrap();
            println!("🔍 Searching devices: '{}'", query);

            let all_devices: Vec<Device> = (0..devices_clone.row_count())
                .filter_map(|i| devices_clone.row_data(i))
                .collect();

            let current_filter = ui.get_device_filter();
            let filtered = DeviceDetector::filter_devices(&all_devices, query.as_str(), current_filter.as_str());
            filtered_clone.set_vec(filtered);
        });
    }

    // Filter devices handler
    {
        let devices_clone = devices_model.clone();
        let filtered_clone = filtered_devices_model.clone();
        let ui_weak = ui.as_weak();
        ui.on_filter_devices(move |filter| {
            let ui = ui_weak.unwrap();
            println!("🎯 Filtering devices by: {}", filter);

            let all_devices: Vec<Device> = (0..devices_clone.row_count())
                .filter_map(|i| devices_clone.row_data(i))
                .collect();

            let current_query = ui.get_search_query();
            let filtered = DeviceDetector::filter_devices(&all_devices, current_query.as_str(), filter.as_str());
            filtered_clone.set_vec(filtered);
        });
    }

    // View mode change handler
    {
        let ui_weak = ui.as_weak();
        ui.on_change_view_mode(move |mode| {
            let ui = ui_weak.unwrap();
            ui.set_device_view_mode(mode);

            // Use capitalized variants (Rust is case-sensitive)
            let mode_str = match mode {
                ViewMode::List => "List",
                ViewMode::Grid => "Grid",
                ViewMode::Detailed => "Detailed",
            };
            println!("👁️ Changed view mode to: {}", mode_str);
        });
    }

    // Enhanced wiping handler
    {
        let ui_weak = ui.as_weak();
        ui.on_start_wiping(move || {
            let _ui = ui_weak.unwrap();

            println!("🗑️ Starting enhanced wiping process...");

            let ui_clone = ui_weak.clone();
            tokio::spawn(async move {
                let wiping_steps = [
                    (5, "🔍 Analyzing selected devices..."),
                    (10, "🔐 Initializing secure channels..."),
                    (15, "⚡ Starting preliminary data scan..."),
                    (25, "🧹 Performing NIST 800-88 Clear operation..."),
                    (35, "🔄 Pass 1/7: Random pattern overwrite..."),
                    (45, "🔄 Pass 2/7: Complementary pattern..."),
                    (55, "🔄 Pass 3/7: Random verification..."),
                    (65, "🔄 Pass 4/7: DoD 5220.22-M pattern..."),
                    (75, "🔄 Pass 5/7: Gutmann algorithm..."),
                    (85, "🔄 Pass 6/7: Final random overwrite..."),
                    (90, "✅ Pass 7/7: Verification scan..."),
                    (95, "📋 Generating compliance certificate..."),
                    (98, "🔒 Finalizing security audit trail..."),
                    (100, "🎉 Secure wiping completed successfully!"),
                ];

                for (progress, status) in wiping_steps.iter() {
                    if let Some(ui) = ui_clone.upgrade() {
                        ui.set_wiping_progress(*progress);
                        ui.set_wiping_status(SharedString::from(*status));
                    }

                    // Variable delay for more realistic progress
                    let delay = if *progress < 50 { 1500 } else { 2000 };
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                }

                // Show completion for a few seconds
                tokio::time::sleep(Duration::from_secs(4)).await;

                if let Some(ui) = ui_clone.upgrade() {
                    ui.set_show_wiping(false);
                    ui.set_show_devices(false);
                    ui.set_wiping_progress(0);
                    ui.set_wiping_status(SharedString::from(""));

                    // Reset device selections
                    let devices_count = ui.get_devices().row_count();
                    for i in 0..devices_count {
                        if let Some(mut device) = ui.get_devices().row_data(i) {
                            device.selected = false;
                            ui.get_devices().set_row_data(i, device);
                        }
                    }
                }
            });
        });
    }

    // Subscription validation handler
    {
        let ui_weak = ui.as_weak();
        ui.on_validate_subscription(move |key| {
            let ui = ui_weak.unwrap();
            println!("🔑 Validating subscription key: {}", key);

            // Demo validation logic
            match key.as_str() {
                "TRIAL-2024" => {
                    ui.set_has_subscription(true);
                    println!("✅ Trial subscription activated");
                },
                "PRO-KEY-123" => {
                    ui.set_has_subscription(true);
                    println!("✅ Pro subscription activated");
                },
                "ENTERPRISE-456" => {
                    ui.set_has_subscription(true);
                    println!("✅ Enterprise subscription activated");
                },
                _ => {
                    ui.set_has_subscription(false);
                    println!("❌ Invalid subscription key");
                }
            }
        });
    }

    // Print startup information
    println!("🚀 Clean Slate Pro - Advanced Data Wiping Platform");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("💡 Demo Credentials:");
    println!("   Username: demo");
    println!("   Password: demo123");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("🔑 Demo Subscription Keys:");
    println!("   TRIAL-2024     → Trial Plan (3 devices)");
    println!("   PRO-KEY-123    → Pro Plan (10 devices)");
    println!("   ENTERPRISE-456 → Enterprise Plan (50 devices)");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("✨ Features:");
    println!("   • Advanced user authentication & registration");
    println!("   • Subscription-based device limits");
    println!("   • Real-time device detection & filtering");
    println!("   • Multiple view modes (List/Grid/Detailed)");
    println!("   • Enhanced wiping with progress tracking");
    println!("   • Security settings & audit trails");
    println!("   • Modern responsive UI with animations");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    ui.run()
}
