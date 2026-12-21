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
            _ => {}
        }
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::{outline, FirstInline, Node};

    /// The offsets and code spans of every heading in `source`.
    fn headings(source: &str) -> Vec<(u8, Option<String>, String)> {
        outline(source)
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::Heading {
                    level, first, text, ..
                } => Some((
                    level,
                    first.and_then(|inline: FirstInline| inline.code),
                    text,
                )),
                _ => None,
            })
            .collect()
    }

    /// R10 — a heading's first inline element decides whether it is addressed, and only a
    /// code span in that position counts.
    #[test]
    fn a_leading_code_span_is_the_only_thing_that_addresses_a_heading() {
        // zero: no code span at all.
        assert_eq!(
            headings("## The system shall accept an order\n"),
            vec![(2, None, "The system shall accept an order".to_owned())]
        );
        // one: a leading code span is the address.
        assert_eq!(
            headings("## `req-x-8cda` an order\n"),
            vec![(
                2,
                Some("req-x-8cda".to_owned()),
                "req-x-8cda an order".to_owned()
            )]
        );
        // many: a code span that is not first leaves the heading unaddressed, whatever else
        // the line holds.
        assert_eq!(
            headings("## The system shall accept a `submitted` `order`\n"),
            vec![(
                2,
                None,
                "The system shall accept a submitted order".to_owned()
            )]
        );
    }

    /// Spike A1 Trap 2 — a heading's recorded end includes its newline, so a zero-length gap
    /// to the next line is what "immediately under the heading" means.
    #[test]
    fn a_headings_end_is_the_start_of_the_next_line() {
        // one: the only heading in the document.
        let source: &str = "## A requirement\nverification: exempt\n";
        let ends: Vec<usize> = outline(source)
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::Heading { end, .. } => Some(end),
                _ => None,
            })
            .collect();
        assert_eq!(ends, vec![17]);
        assert_eq!(&source[17..], "verification: exempt\n");
    }

    /// R17 — an ordinal on a list is visible in the outline, because it is a refusal.
    #[test]
    fn a_list_reports_whether_it_was_written_with_ordinals() {
        // one: an unordered list.
        let unordered: Vec<bool> = outline("- a\n")
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::ListStart { ordered } => Some(ordered),
                _ => None,
            })
            .collect();
        assert_eq!(unordered, vec![false]);
        // many: an ordered list, two items, one opening.
        let ordered: Vec<bool> = outline("1. a\n2. b\n")
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::ListStart { ordered } => Some(ordered),
                _ => None,
            })
            .collect();
        assert_eq!(ordered, vec![true]);
    }

    /// A nested list item is elaboration, not a criterion, so it never reaches the outline as
    /// an item of its own.
    #[test]
    fn only_top_level_items_reach_the_outline() {
        // many: two top-level items, one of them carrying a nested list.
        let items: Vec<String> = outline("- first\n  - nested\n- second\n")
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::Item { text, .. } => Some(text),
                _ => None,
            })
            .collect();
        assert_eq!(items.len(), 2);
        assert!(items[0].starts_with("first"));
        assert_eq!(items[1], "second");
    }

    /// Two blocks of one item are two runs of text, so a word cannot cross the boundary
    /// between them without the item's text changing.
    #[test]
    fn the_blocks_of_an_item_are_separated() {
        // zero: an item of one block carries no separator.
        assert_eq!(item_texts("- first\n"), vec!["first".to_owned()]);
        // one: a nested item is set apart from the text above it.
        assert_eq!(
            item_texts("- first\n  - nested\n"),
            vec!["first nested".to_owned()]
        );
        // many: a second paragraph and a nested item, each set apart.
        assert_eq!(
            item_texts("- first\n\n  second\n\n  - nested\n"),
            vec!["first second nested".to_owned()]
        );
    }

    /// A line break inside a statement is layout: it reads as one space, so a statement
    /// wrapped onto a second line keeps its text, and with it its digest.
    #[test]
    fn a_wrapped_item_reads_as_one_line() {
        // one: a single item wrapped once.
        assert_eq!(
            item_texts("- first\n  second\n"),
            vec!["first second".to_owned()]
        );
    }

    /// The text of every top-level item in `source`.
    fn item_texts(source: &str) -> Vec<String> {
        outline(source)
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::Item { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    }

    /// The frontmatter body reaches the outline as raw text; nothing here interprets it.
    #[test]
    fn the_frontmatter_body_is_carried_out_verbatim() {
        // zero: a document without frontmatter yields no frontmatter node.
        let none: Vec<String> = outline("## A requirement\n")
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::Frontmatter(body) => Some(body),
                _ => None,
            })
            .collect();
        assert_eq!(none.len(), 0);
        // one: a document with frontmatter yields exactly one.
        let some: Vec<String> = outline("---\nprefix: req-x\n---\n\n## A requirement\n")
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::Frontmatter(body) => Some(body),
                _ => None,
            })
            .collect();
        assert_eq!(some, vec!["prefix: req-x\n".to_owned()]);
    }

    /// The splice point of an item is where its text begins, past the list marker.
    #[test]
    fn an_items_first_inline_starts_past_the_marker() {
        // one: a single unaddressed item.
        let source: &str = "- The response carries the id.\n";
        let offsets: Vec<usize> = outline(source)
            .into_iter()
            .filter_map(|node: Node| match node {
                Node::Item { first, .. } => first.map(|inline: FirstInline| inline.at),
                _ => None,
            })
            .collect();
        assert_eq!(offsets, vec![2]);
        assert_eq!(&source[2..], "The response carries the id.\n");
    }
}
