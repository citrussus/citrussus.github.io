use crate::{element::Element, shorthands::script};

pub fn refresh_script() -> Element {
    script().c(r#"
        let ws = new WebSocket("ws://127.0.0.1:6768")

        ws.onmessage = (message) => {
            if (message.data == "refresh pls.") {
                window.location.reload()
            }
        }
    "#)
}
