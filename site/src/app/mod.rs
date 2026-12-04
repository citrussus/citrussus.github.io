mod homepage;

use fops::prelude::*;

use crate::app::homepage::homepage;

fn wrap_headers(subpage: &str, children: impl Into<Component>) -> Element {
    html().c((
        head().c([
            meta("charset", "UTF-8"),
            meta("name", "viewport").attribute("content", "width=device-width, initial-scale=1.0"),
            title("Citrus"),
            meta("description", "personal website of a fop"),
            meta("name", "robots.txt").attribute("content", "index, follow"),
            link("canonical", format!("https://fops.rs{subpage}")),
            refresh_script(),
        ]),
        children,
    ))
}

pub fn app() -> Router {
    let otherpage = body().c(h1().c("Goodbye world!"));

    Router::new()
        .route("/", wrap_headers("", homepage()))
        .route("/other/", wrap_headers("/other", otherpage))
}
