mod auth;
mod devices;
mod wiping;

use slint::{SharedString, Model}; // ✅ Import Model trait
use std::time::Duration;

// Include the generated Slint code
slint::include_modules!();

#[tokio::main]
async fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    // Create sample devices using the generated Device struct
    let sample_devices = vec![
        Device {
            id: SharedString::from("DEV001"),
            name: SharedString::from("Samsung SSD 980"),
            type_: SharedString::from("SSD"),
            size: SharedString::from("1TB"),
            selected: false,
        },
        Device {
            id: SharedString::from("DEV002"),
            name: SharedString::from("Western Digital HDD"),
            type_: SharedString::from("HDD"),
            size: SharedString::from("2TB"),
            selected: false,
        },
        Device {
            id: SharedString::from("DEV003"),
            name: SharedString::from("Kingston USB Drive"),
            type_: SharedString::from("USB"),
            size: SharedString::from("64GB"),
            selected: false,
        },
    ];

    // Convert to Slint model
    let devices_model = std::rc::Rc::new(slint::VecModel::from(sample_devices));
    ui.set_devices(devices_model.clone().into());

    // Handle login
    let ui_weak = ui.as_weak();
    ui.on_login(move |username, password| {
        let ui = ui_weak.unwrap();
        println!("Login attempt: {} / {}", username, password);

        if !username.is_empty() && !password.is_empty() {
            ui.set_is_logged_in(true);
            ui.set_current_user(username);
            println!("Login successful!");
        } else {
            println!("Invalid credentials");
        }
    });

    // Handle load devices
    let ui_weak = ui.as_weak();
    ui.on_load_devices(move || {
        let _ui = ui_weak.unwrap();
        println!("Loading devices...");
    });

    // Handle device selection
    let devices_clone = devices_model.clone();
    let ui_weak = ui.as_weak();
    ui.on_device_selected(move |index, selected| {
        let _ui = ui_weak.unwrap();
        if let Some(mut device) = devices_clone.row_data(index as usize) {
            device.selected = selected;
            devices_clone.set_row_data(index as usize, device);
            println!("Device {} selection: {}", index, selected);
        }
    });

    // Handle start wiping
    let ui_weak = ui.as_weak();
    ui.on_start_wiping(move || {
        let _ui = ui_weak.unwrap();

        println!("Starting wiping process...");

        let ui_clone = ui_weak.clone();
        tokio::spawn(async move {
            let steps = [
                (10, "Initializing secure wipe..."),
                (25, "Performing NIST 800-88 Clear..."),
                (50, "Executing multi-pass overwrite..."),
                (75, "Verifying data destruction..."),
                (90, "Generating compliance certificate..."),
                (100, "Wiping completed successfully! 🎉"),
            ];

            for (progress, status) in steps.iter() {
                if let Some(ui) = ui_clone.upgrade() {
                    ui.set_wiping_progress(*progress);
                    ui.set_wiping_status(SharedString::from(*status));
                }
                tokio::time::sleep(Duration::from_secs(2)).await;
            }

            tokio::time::sleep(Duration::from_secs(3)).await;
            if let Some(ui) = ui_clone.upgrade() {
                ui.set_show_wiping(false);
                ui.set_show_devices(false);
                ui.set_wiping_progress(0);
                ui.set_wiping_status(SharedString::from(""));
            }
        });
    });

    println!("🚀 Clean Slate GUI started!");
    println!("💡 Default login: any username/password will work for demo");

    ui.run()
}
