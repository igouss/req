//! The markdown event stream, reduced to the handful of facts `req` needs.
//!
//! This is the only file that knows `pulldown-cmark` exists. It answers three questions and
//! nothing else: where does each heading and list item start, is its first inline element a
//! code span, and where does a heading's line end (Spike A1 Trap 2 — the attribute block is
//! read from the raw source by the zero-gap rule, never from the event stream).
//!
//! Ledger: R10, R11, R15, R17.

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// The first inline element of a heading or a list item.
#[derive(Debug, Clone)]
pub(crate) struct FirstInline {
    /// The byte offset its text starts at — the splice point for a minted id.
    pub(crate) at: usize,
    /// Its text when it is a code span, `None` for every other kind of element.
    pub(crate) code: Option<String>,
}

/// One structural fact about a document, in source order.
#[derive(Debug, Clone)]
pub(crate) enum Node {
    /// The YAML frontmatter's body.
    Frontmatter(String),
    /// A heading of any level.
    Heading {
        /// `1` for `#`, `2` for `##`, and so on.
        level: u8,
        /// The byte offset just past the heading's line, including its newline.
        end: usize,
        /// Its first inline element, absent when the heading holds no text at all.
        first: Option<FirstInline>,
        /// Its plain text, code spans unwrapped.
        text: String,
    },
    /// A list opens.
    ListStart {
        /// Was it written with ordinals?
        ordered: bool,
    },
    /// A list closes.
    ListEnd,
    /// A top-level item of the list that is currently open.
    Item {
        /// Its first inline element, absent when the item holds no text at all.
        first: Option<FirstInline>,
        /// Its plain text, code spans unwrapped.
        text: String,
    },
}

/// What the walk is currently accumulating text into.
enum Collecting {
    /// Prose, or anything else this module ignores.
    Nothing,
    /// The frontmatter body.
    Frontmatter(String),
    /// A heading.
    Heading {
        /// Its level.
        level: u8,
        /// The byte offset just past its line.
        end: usize,
        /// Its first inline element so far.
        first: Option<FirstInline>,
        /// Its text so far.
        text: String,
    },
    /// A top-level list item.
    Item {
        /// Its first inline element so far.
        first: Option<FirstInline>,
        /// Its text so far.
        text: String,
    },
}

/// `1` for `#`, `2` for `##`, and so on.
fn depth_of(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Record an inline element into whatever is being collected.
fn absorb(collecting: &mut Collecting, at: usize, code: Option<&str>, rendered: &str) {
    let (first, text): (&mut Option<FirstInline>, &mut String) = match *collecting {
        Collecting::Heading {
            ref mut first,
            ref mut text,
            ..
        }
        | Collecting::Item {
            ref mut first,
            ref mut text,
        } => (first, text),
        Collecting::Frontmatter(ref mut body) => {
            body.push_str(rendered);
            return;
        }
        Collecting::Nothing => return,
    };
    if first.is_none() {
        *first = Some(FirstInline {
            at,
            code: code.map(str::to_owned),
        });
    }
    text.push_str(rendered);
}

/// Mark a block boundary inside an item that already holds text.
///
/// A second paragraph or a nested item starts a new block, and the event stream puts nothing
/// between two blocks. Without a separator `first` then `nested` would read as `firstnested`,
/// and moving a word across the boundary would leave the item's text unchanged.
fn separate(collecting: &mut Collecting) {
    if let Collecting::Item {
        first: Some(_),
        ref mut text,
    } = *collecting
    {
        text.push(' ');
    }
}

/// Reduce `source` to the structural facts `req` reads.
///
/// Nested list items produce no [`Node::Item`]: a criterion is a top-level item of the
/// acceptance list, and a sub-list under one is elaboration.
pub(crate) fn outline(source: &str) -> Vec<Node> {
    let mut options: Options = Options::empty();
    options.insert(Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);

    let mut nodes: Vec<Node> = Vec::new();
    let mut collecting: Collecting = Collecting::Nothing;
    let mut item_depth: usize = 0;

    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        match event {
            Event::Start(Tag::MetadataBlock(_)) => {
                collecting = Collecting::Frontmatter(String::new());
            }
            Event::End(TagEnd::MetadataBlock(_)) => {
                if let Collecting::Frontmatter(body) =
                    std::mem::replace(&mut collecting, Collecting::Nothing)
                {
                    nodes.push(Node::Frontmatter(body));
                }
            }
            Event::Start(Tag::Heading { level, .. }) => {
                collecting = Collecting::Heading {
                    level: depth_of(level),
                    end: range.end,
                    first: None,
                    text: String::new(),
                };
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Collecting::Heading {
                    level,
                    end,
                    first,
                    text,
                } = std::mem::replace(&mut collecting, Collecting::Nothing)
                {
                    nodes.push(Node::Heading {
                        level,
                        end,
                        first,
                        text,
                    });
                }
            }
            Event::Start(Tag::List(ordinal)) => {
                nodes.push(Node::ListStart {
                    ordered: ordinal.is_some(),
                });
            }
            Event::End(TagEnd::List(_)) => nodes.push(Node::ListEnd),
            Event::Start(Tag::Item) => {
                item_depth += 1;
                if item_depth == 1 {
                    collecting = Collecting::Item {
                        first: None,
                        text: String::new(),
                    };
                } else {
                    separate(&mut collecting);
                }
            }
            Event::Start(Tag::Paragraph) => separate(&mut collecting),
            Event::End(TagEnd::Item) => {
                if item_depth == 1 {
                    if let Collecting::Item { first, text } =
                        std::mem::replace(&mut collecting, Collecting::Nothing)
                    {
                        nodes.push(Node::Item { first, text });
                    }
                }
                item_depth = item_depth.saturating_sub(1);
            }
            Event::Code(ref span) => absorb(&mut collecting, range.start, Some(span), span),
            Event::Text(ref run) => absorb(&mut collecting, range.start, None, run),
            Event::SoftBreak | Event::HardBreak => {
                absorb(&mut collecting, range.start, None, " ");
            }
            Event::Start(_)
            | Event::End(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
    nodes
}
