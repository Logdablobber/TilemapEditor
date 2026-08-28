use slint::ModelRc;

mod tilesets;
mod primatives;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let main_window = MainWindow::new()?;

	main_window.set_size(64.0);

	main_window.set_Tileset();

    main_window.run()
}