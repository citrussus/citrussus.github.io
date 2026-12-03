use std::{
    io,
    process::{Command, ExitStatus},
};

pub fn run(is_release: bool, package: Option<&str>) -> io::Result<ExitStatus> {
    let mut cmd = Command::new("cargo");
    cmd.arg("run");

    if let Some(p) = package {
        cmd.args(["--package", p]);
    }

    if is_release {
        cmd.arg("--release");
    }

    cmd.status()
}
