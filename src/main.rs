use slint::PlatformError;

fn main() -> Result<(), PlatformError> {
    let app = MainWindow::new()?;
    let app_weak = app.as_weak();

    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if let Some(app) = app_weak.upgrade() {
                if app.get_wiping() {
                    let p = app.get_progress();
                    if p < 100 {
                        app.set_progress(p + 1);
                    } else {
                        app.set_wiping(false);
                        app.set_selected_device(slint::SharedString::from(""));
                    }
                }
            }
        }
    });

    app.run()
}