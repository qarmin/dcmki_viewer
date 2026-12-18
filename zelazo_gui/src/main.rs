#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command line tool prints its result"
)]

use std::process::ExitCode;

use handsome_logger::{ColorChoice, ConfigBuilder, TermLogger, TerminalMode};
use log::Record;

/// Our own records at every level, everything else from warnings up.
fn filter_log(record: &Record) -> bool {
    match record.module_path() {
        Some(path) if path.starts_with("dcmki_viewer") => true,
        Some(_) => record.level() <= log::Level::Warn,
        None => true,
    }
}

fn main() -> ExitCode {
    let config = ConfigBuilder::default().set_message_filtering(Some(filter_log)).build();
    let _ = TermLogger::init(config, TerminalMode::Mixed, ColorChoice::Auto);
    match dcmki_viewer_zelazo::run(std::env::args().skip(1)) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
