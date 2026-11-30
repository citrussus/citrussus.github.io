use std::{path::PathBuf, str::ParseBoolError};

use thiserror::Error;

use crate::parser::ParseError::{FlagMissingValue, FlagValue};

pub enum AppArgs {
    Build(BuildArgs),
    Watch(WatchArgs),
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("missing subcommand")]
    MissingSubcommand,
    #[error("invalid subcommand: `{0}`")]
    InvalidSubcommand(String),
    #[error("unknown argument: `{0}`")]
    UnknownArgument(String),
    #[error("flag `{0}` is missing a value")]
    FlagMissingValue(String),
    #[error("flag `{0}` received another flag `{1}` as a value")]
    FlagValue(String, String),
    #[error("flag `{0}` was defined twice")]
    DuplicateFlag(String),
    #[error(transparent)]
    ParseBool(#[from] ParseBoolError),
    #[error("missing positional argument: [{0}]")]
    MissingPositionalArgument(String),
}

impl AppArgs {
    pub fn from_args(mut args: impl Iterator<Item = String>) -> Result<Self, ParseError> {
        let subcommand = args.nth(1).ok_or(ParseError::MissingSubcommand)?;

        match subcommand.as_str() {
            "build" => Self::from_build_args(&mut args),
            "watch" => Self::from_watch_args(&mut args),
            _ => Err(ParseError::InvalidSubcommand(subcommand)),
        }
    }
    fn from_build_args(args: &mut impl Iterator<Item = String>) -> Result<Self, ParseError> {
        let mut package: Option<String> = None;
        let mut is_release: bool = false;

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--package" | "-p" => {
                    if package.is_some() {
                        return Err(ParseError::DuplicateFlag("--package (-p)".to_string()));
                    }
                    package = Some(validate_flag("--package (-p)", args.next())?)
                }
                "--release" | "-r" => {
                    if is_release {
                        return Err(ParseError::DuplicateFlag("--release (-r)".to_string()));
                    }
                    is_release = true
                }
                _ => return Err(ParseError::UnknownArgument(arg)),
            }
        }

        Ok(AppArgs::Build(BuildArgs {
            package,
            is_release,
        }))
    }

    fn from_watch_args(args: &mut impl Iterator<Item = String>) -> Result<Self, ParseError> {
        let mut root: Option<PathBuf> = None;
        let mut package: Option<String> = None;

        let mut positional_i = 0;

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--package" | "-p" => {
                    if package.is_some() {
                        return Err(ParseError::DuplicateFlag("--package (-p)".to_string()));
                    }
                    package = Some(validate_flag("--package (-p)", args.next())?)
                }
                flag if flag.starts_with('-') => return Err(ParseError::UnknownArgument(arg)),
                _ => {
                    match positional_i {
                        0 => root = Some(PathBuf::from(arg)),
                        _ => return Err(ParseError::UnknownArgument(arg)),
                    };
                    positional_i += 1;
                }
            }
        }

        Ok(AppArgs::Watch(WatchArgs {
            package,
            root: root.ok_or(ParseError::MissingPositionalArgument("root".to_string()))?,
        }))
    }
}

fn validate_flag(flag: &str, value: Option<String>) -> Result<String, ParseError> {
    let value = value.ok_or_else(|| FlagMissingValue(flag.to_string()))?;
    if value.starts_with('-') {
        return Err(FlagValue(flag.to_string(), value));
    }

    Ok(value)
}

pub struct BuildArgs {
    pub package: Option<String>,
    pub is_release: bool,
}

pub struct WatchArgs {
    pub package: Option<String>,
    pub root: PathBuf,
}
