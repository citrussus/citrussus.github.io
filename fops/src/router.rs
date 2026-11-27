use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

use crate::{component::Component, render::Render};

#[derive(Debug, Default)]
pub struct Router {
    routes: Vec<(PathBuf, Component)>,
}

impl Router {
    pub fn new() -> Self {
        Self { routes: Vec::new() }
    }

    pub fn route<P: AsRef<Path>, C: Into<Component>>(mut self, path: P, component: C) -> Self {
        let path = path.as_ref();
        let component = component.into();

        if let Some((_, c)) = self.routes.iter_mut().find(|(p, _)| *p == path) {
            *c = component;
        } else {
            self.routes.push((path.to_path_buf(), component));
        }

        self
    }

    pub fn generate(&self, dest: impl AsRef<Path>) -> io::Result<()> {
        let dest = dest.as_ref();

        for (route, component) in &self.routes {
            let route = route.trim_prefix("/");
            let dir = dest.join(route);

            fs::create_dir_all(&dir)?;
            let mut file = File::create(dir.join("index.html"))?;

            component.render(&mut file)?;
        }

        Ok(())
    }
}
