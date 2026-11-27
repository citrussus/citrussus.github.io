use std::io;

pub trait Render {
    fn render(&self, destination: &mut impl io::Write) -> io::Result<()>;
}
