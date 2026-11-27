use std::{io, panic::Location};

use crate::{component::Component, render::Render, tag::Tag};

#[derive(Debug, Clone)]
pub struct Element {
    tag: Tag,
    attributes: Vec<(String, String)>,
    children: Vec<Component>,
}

macro_rules! define_constructors {
    ($($name:ident => $value:expr),+ $(,)?) => {
        $(
            pub fn $name() -> Self {
                Self::new($value)
            }
        )+
    };
}

impl Element {
    pub fn new(tag: Tag) -> Self {
        Self {
            tag,
            attributes: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Appends an attribute onto this element
    pub fn attribute<K: Into<String>, V: Into<String>>(mut self, key: K, value: V) -> Self {
        let key = key.into();
        let value = value.into();

        if let Some((_, v)) = self
            .attributes
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(&key))
        {
            *v = value;
        } else {
            self.attributes.push((key, value));
        }

        self
    }

    #[track_caller]
    /// Appends a child onto this element
    pub fn c(mut self, c: impl Into<Component>) -> Self {
        if self.tag.is_void() {
            let caller = Location::caller();

            eprintln!(
                "\x1b[33mWarning: <{}> with children is invalid html ({}:{})\x1b[0m",
                self.tag,
                caller.file(),
                caller.line(),
            );
        }

        self.children.push(c.into());
        self
    }

    define_constructors!(
        a => Tag::A,
        abbr => Tag::Abbr,
        address => Tag::Address,
        area => Tag::Area,
        article => Tag::Article,
        aside => Tag::Aside,
        audio => Tag::Audio,
        b => Tag::B,
        base => Tag::Base,
        bdi => Tag::Bdi,
        bdo => Tag::Bdo,
        blockquote => Tag::Blockquote,
        body => Tag::Body,
        br => Tag::Br,
        button => Tag::Button,
        canvas => Tag::Canvas,
        caption => Tag::Caption,
        cite => Tag::Cite,
        code => Tag::Code,
        col => Tag::Col,
        colgroup => Tag::Colgroup,
        data => Tag::Data,
        datalist => Tag::Datalist,
        dd => Tag::Dd,
        del => Tag::Del,
        details => Tag::Details,
        dfn => Tag::Dfn,
        dialog => Tag::Dialog,
        div => Tag::Div,
        dl => Tag::Dl,
        dt => Tag::Dt,
        em => Tag::Em,
        embed => Tag::Embed,
        fieldset => Tag::Fieldset,
        figcaption => Tag::Figcaption,
        figure => Tag::Figure,
        footer => Tag::Footer,
        form => Tag::Form,
        h1 => Tag::H1,
        h2 => Tag::H2,
        h3 => Tag::H3,
        h4 => Tag::H4,
        h5 => Tag::H5,
        h6 => Tag::H6,
        head => Tag::Head,
        header => Tag::Header,
        hgroup => Tag::Hgroup,
        hr => Tag::Hr,
        html => Tag::Html,
        i => Tag::I,
        iframe => Tag::Iframe,
        img => Tag::Img,
        input => Tag::Input,
        ins => Tag::Ins,
        kbd => Tag::Kbd,
        label => Tag::Label,
        legend => Tag::Legend,
        li => Tag::Li,
        link => Tag::Link,
        main => Tag::Main,
        map => Tag::Map,
        mark => Tag::Mark,
        menu => Tag::Menu,
        meta => Tag::Meta,
        meter => Tag::Meter,
        nav => Tag::Nav,
        noscript => Tag::Noscript,
        object => Tag::Object,
        ol => Tag::Ol,
        optgroup => Tag::Optgroup,
        option => Tag::Option,
        output => Tag::Output,
        p => Tag::P,
        picture => Tag::Picture,
        pre => Tag::Pre,
        progress => Tag::Progress,
        q => Tag::Q,
        rp => Tag::Rp,
        rt => Tag::Rt,
        ruby => Tag::Ruby,
        s => Tag::S,
        samp => Tag::Samp,
        script => Tag::Script,
        search => Tag::Search,
        section => Tag::Section,
        select => Tag::Select,
        selectedcontent => Tag::Selectedcontent,
        slot => Tag::Slot,
        small => Tag::Small,
        source => Tag::Source,
        span => Tag::Span,
        strong => Tag::Strong,
        style => Tag::Style,
        sub => Tag::Sub,
        summary => Tag::Summary,
        sup => Tag::Sup,
        table => Tag::Table,
        tbody => Tag::Tbody,
        td => Tag::Td,
        template => Tag::Template,
        textarea => Tag::Textarea,
        tfoot => Tag::Tfoot,
        th => Tag::Th,
        thead => Tag::Thead,
        time => Tag::Time,
        title => Tag::Title,
        tr => Tag::Tr,
        track => Tag::Track,
        u => Tag::U,
        ul => Tag::Ul,
        var => Tag::Var,
        video => Tag::Video,
        wbr => Tag::Wbr,
    );
}

impl Render for Element {
    fn render(&self, destination: &mut impl io::Write) -> io::Result<()> {
        let tag = &self.tag;

        write!(destination, "<{tag}")?;

        for (key, value) in &self.attributes {
            let escaped_value = escape_quotes(value);
            write!(destination, " {key}=\"{escaped_value}\"")?;
        }

        write!(destination, ">")?;

        if !tag.is_void() {
            for child in &self.children {
                child.render(destination)?;
            }

            write!(destination, "</{tag}>")?;
        }

        Ok(())
    }
}

fn escape_quotes(s: impl Into<String>) -> String {
    s.into().replace("\"", "\\\"")
}
