pub mod inotify;
mod parser;
pub mod poll;
mod refresh_server;
mod watcher;

use std::{
    env, io,
    process::{Command, ExitCode},
};

use thiserror::Error;

use crate::{
    parser::{AppArgs, BuildArgs, ParseError},
    watcher::{WatchError, watch},
};

#[derive(Debug, Error)]
enum AppError {
    #[error("(parser) {0}")]
    Parse(#[from] ParseError),
    #[error("(io) {0}")]
    Io(#[from] io::Error),
    #[error("(watch) {0}")]
    Watch(#[from] WatchError),
}

fn main() -> ExitCode {
    if let Err(e) = AppArgs::from_args(env::args())
        .map_err(AppError::Parse)
        .and_then(|args| match args {
            AppArgs::Build(build_args) => generate(&build_args).map_err(AppError::Io),
            AppArgs::Watch(watch_args) => watch(&watch_args).map_err(Into::into),
        })
    {
        eprintln!("\x1b[31merror\x1b[0m: {e}");
        return ExitCode::FAILURE;
    };

    ExitCode::SUCCESS
}

fn generate(build_args: &BuildArgs) -> io::Result<()> {
    let mut cmd = Command::new("cargo");
    cmd.arg("run");

    if let Some(p) = build_args.package.as_deref() {
        cmd.args(["--package", p]);
    }

    if build_args.is_release {
        cmd.arg("--release");
    }

    let exit_code = cmd.status()?;
    if !exit_code.success() {
        return Err(io::Error::other(format!(
            "cargo exited with exit code {exit_code}"
        )));
    }

    Ok(())
}
