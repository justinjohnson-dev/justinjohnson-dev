//! Rewrites `<!--NAME-->…<!--/NAME-->` blocks in README.md and leaves the
//! rest of the hand-written file alone.

pub fn replace_block(doc: &str, name: &str, body: &str) -> Option<String> {
    let open = format!("<!--{name}-->");
    let close = format!("<!--/{name}-->");
    let start = doc.find(&open)? + open.len();
    let end = start + doc[start..].find(&close)?;
    Some(format!("{}{}{}", &doc[..start], body, &doc[end..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_and_is_idempotent() {
        let doc = "a <!--TICK-->old<!--/TICK--> b";
        let once = replace_block(doc, "TICK", "new").unwrap();
        assert_eq!(once, "a <!--TICK-->new<!--/TICK--> b");
        assert_eq!(replace_block(&once, "TICK", "new").unwrap(), once);
        assert!(replace_block("no markers", "TICK", "x").is_none());
    }
}
