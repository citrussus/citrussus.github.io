use std::vec;

use crate::{element::Element, render::Render};

#[derive(Debug, Clone)]
pub enum Component {
    Element(Element),
    Text(String),
    Fragment(Vec<Component>),
}

impl From<Element> for Component {
    fn from(value: Element) -> Self {
        Self::Element(value)
    }
}

impl From<&str> for Component {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<String> for Component {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl<C: Into<Component>> From<Vec<C>> for Component {
    fn from(value: Vec<C>) -> Self {
        Self::Fragment(value.into_iter().map(Into::into).collect())
    }
}

impl<C: Into<Component>, const N: usize> From<[C; N]> for Component {
    fn from(value: [C; N]) -> Self {
        Self::Fragment(value.into_iter().map(Into::into).collect())
    }
}

impl<A: Into<Component>, B: Into<Component>> From<(A, B)> for Component {
    fn from(value: (A, B)) -> Self {
        Self::from([value.0.into(), value.1.into()])
    }
}

impl From<()> for Component {
    fn from(_: ()) -> Self {
        Self::Fragment(vec![])
    }
}

impl<C: Into<Component>> From<Option<C>> for Component {
    fn from(value: Option<C>) -> Self {
        match value {
            Some(c) => c.into(),
            None => Self::Fragment(vec![]),
        }
    }
}

impl Render for Component {
    fn render(&self, destination: &mut impl std::io::Write) -> std::io::Result<()> {
        match self {
            Self::Element(elem) => elem.render(destination),
            Self::Text(s) => write!(destination, "{s}"),
            Self::Fragment(children) => {
                for child in children {
                    child.render(destination)?;
                }
                Ok(())
            }
        }
    }
}
