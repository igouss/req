//! The `--format json` verdict: three fixed fields, in a fixed order, written by hand.
//!
//! A machine reading a verdict needs the same shape every run, which a derive macro over a
//! struct would also give — but it would put a serialisation vocabulary one `use` away from
//! the domain, and the object is four lines. The order is the order the fields are listed in.
//!
//! Ledger: R30.

/// One field of the verdict object.
pub enum Field {
    /// A string field.
    Text(&'static str, String),
    /// A number field.
    Number(&'static str, i64),
    /// A list-of-strings field.
    List(&'static str, Vec<String>),
}

/// `value` as a JSON string literal.
fn string(value: &str) -> String {
    let escaped: String = value
        .chars()
        .map(|character: char| match character {
            '"' => "\\\"".to_owned(),
            '\\' => "\\\\".to_owned(),
            '\n' => "\\n".to_owned(),
            '\r' => "\\r".to_owned(),
            '\t' => "\\t".to_owned(),
            other if (other as u32) < 0x20 => format!("\\u{:04x}", other as u32),
            other => other.to_string(),
        })
        .collect();
    format!("\"{escaped}\"")
}

/// One field as `"name":value`.
fn pair(field: &Field) -> String {
    match *field {
        Field::Text(name, ref value) => format!("{}:{}", string(name), string(value)),
        Field::Number(name, value) => format!("{}:{value}", string(name)),
        Field::List(name, ref values) => {
            let items: Vec<String> = values.iter().map(|value: &String| string(value)).collect();
            format!("{}:[{}]", string(name), items.join(","))
        }
    }
}

/// The verdict object, with a closing newline.
pub fn object(fields: &[Field]) -> String {
    let body: Vec<String> = fields.iter().map(pair).collect();
    format!("{{{}}}\n", body.join(","))
}

#[cfg(test)]
mod tests {
    use super::{object, string, Field};

    /// R30 — the object carries the fields it was given, in the order it was given them.
    #[test]
    fn the_field_order_is_the_order_they_were_listed_in() {
        // zero: no field at all is still an object.
        assert_eq!(object(&[]), "{}\n");
        // one: a single field.
        assert_eq!(
            object(&[Field::Text("mode", "mint".to_owned())]),
            "{\"mode\":\"mint\"}\n"
        );
        // many: three fields keep their order, whatever their kinds.
        assert_eq!(
            object(&[
                Field::Text("mode", "check".to_owned()),
                Field::Number("exit", 1),
                Field::List("minted", vec!["req-x-8cda".to_owned()]),
            ]),
            "{\"mode\":\"check\",\"exit\":1,\"minted\":[\"req-x-8cda\"]}\n"
        );
    }

    /// A value that holds a quote, a backslash or a control character must not be able to
    /// break out of its string and change the shape a machine reads.
    #[test]
    fn a_string_value_is_escaped() {
        // zero: nothing to escape.
        assert_eq!(string("plain"), "\"plain\"");
        // one: a quote.
        assert_eq!(string("say \"hi\""), "\"say \\\"hi\\\"\"");
        // many: a backslash, a newline and a control character.
        assert_eq!(string("a\\b\nc\u{1}"), "\"a\\\\b\\nc\\u0001\"");
    }

    /// An empty list is an empty array, not an absent field.
    #[test]
    fn an_empty_list_is_still_a_list() {
        // zero: no item.
        assert_eq!(
            object(&[Field::List("minted", Vec::new())]),
            "{\"minted\":[]}\n"
        );
        // many: two items are comma separated.
        assert_eq!(
            object(&[Field::List("minted", vec!["a".to_owned(), "b".to_owned()])]),
            "{\"minted\":[\"a\",\"b\"]}\n"
        );
    }
}
