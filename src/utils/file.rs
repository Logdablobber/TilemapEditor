use std::path::PathBuf;

use rfd::FileDialog;

#[macro_export]
macro_rules! pick_file {
	( $( $x:expr ),* ) => {
		{
			let file = rfd::FileDialog::new()
			$(
				.add_filter($x.0, $x.1)
			)*
				.pick_file();

			file
		}
	};
}

#[macro_export]
macro_rules! save_file {
	( $( $x:expr ),* ) => {
		{
			let file = rfd::FileDialog::new()
			$(
				.add_filter($x.0, $x.1)
			)*
				.save_file();

			file
		}
	};
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileConstraint<'a> {
	pub name: &'a str,
	pub extensions: &'a [&'a str]
}

impl<'a> FileConstraint<'a> {
	pub fn new(name: &'a str, extensions: &'a [&'a str]) -> Self {
		Self {
			name,
			extensions
		}
	}
}

pub fn pick_file(constraints: Vec<FileConstraint<'static>>) -> Option<PathBuf> {
	let mut dialog = FileDialog::new();

	for contraint in &constraints {
		dialog = dialog.add_filter(contraint.name, contraint.extensions);
	}

	dialog.pick_file()
}