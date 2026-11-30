pub mod inotify;
mod parser;
mod watcher;

use std::{
    env, io,
    process::{Command, ExitCode},
};

use thiserror::Error;

use crate::{
    parser::{AppArgs, BuildArgs, ParseError},
    watcher::watch,
};

#[derive(Debug, Error)]
enum AppError {
    #[error("(parser) {0}")]
    Parse(#[from] ParseError),
    #[error("(io) {0}")]
    Io(#[from] io::Error),
}

fn main() -> ExitCode {
    if let Err(e) = AppArgs::from_args(env::args())
        .map_err(AppError::Parse)
        .and_then(|args| {
            match args {
                AppArgs::Build(build_args) => generate(&build_args),
                AppArgs::Watch(watch_args) => watch(&watch_args),
            }
            .map_err(AppError::Io)
        })
    {
        eprintln!("\x1b[31merror\x1b[0m: {e}");
        return ExitCode::FAILURE;
    };

    ExitCode::SUCCESS
}

fn generate(build_args: &BuildArgs) -> io::Result<()> {
    let mut cmd_args = vec!["run"];

    if let Some(p) = build_args.package.as_deref() {
        cmd_args.push("--package");
        cmd_args.push(p);
    }

    if build_args.is_release {
        cmd_args.push("--release");
    }

    let mut handle = Command::new("cargo").args(&cmd_args).spawn()?;
    handle.wait()?;

    Ok(())
}
