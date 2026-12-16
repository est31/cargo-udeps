mod runner;

use cargo::CargoResult;

use crate::runner::Runner;

const WORKSPACE: &str = r#"
[workspace]
members = ["consumer", "local-lib"]
resolver = "2"
"#;

const CONSUMER: &str = r#"
[package]
name = "consumer"
version = "0.1.0"
edition = "2021"

[build-dependencies]
local-lib = { path = "../local-lib" }
"#;

const LIB: &str = r#"
[package]
name = "local-lib"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["rlib", "cdylib"]
"#;

#[test]
fn local_cdylib_build_dependency() -> CargoResult<()> {
	for (build_rs, used) in [
		("fn main() { local_lib::greet(); }", true),
		("fn main() {}", false),
	] {
		let (code, stdout) = Runner::new("cargo_udeps_test_local_cdylib_build_dep")?
			.cargo_toml(WORKSPACE)?
			.dir("consumer/src")?
			.file("consumer/Cargo.toml", CONSUMER)?
			.file("consumer/src/main.rs", "fn main() {}")?
			.file("consumer/build.rs", build_rs)?
			.dir("local-lib/src")?
			.file("local-lib/Cargo.toml", LIB)?
			.file("local-lib/src/lib.rs", "pub fn greet() {}")?
			.run()?;

		if used {
			assert_eq!(0, code, "{stdout}");
		} else {
			assert_eq!(1, code, "{stdout}");
			assert!(stdout.contains("build-dependencies"), "{stdout}");
			assert!(stdout.contains("\"local-lib\""), "{stdout}");
		}
	}
	Ok(())
}
