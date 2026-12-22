//! Shared allowlist and bounded parser for moderation lock keys.
pub const LOCK_TYPES:&[&str]=&[
    "all","msg","media","sticker","gif","game","inline","url","photo",
    "video","audio","voice","document","forward","bot","command","emoji",
];
#[derive(Debug,PartialEq,Eq)]
pub struct LockTypes {pub valid:Vec<String>,pub unknown:Vec<String>}
/// Reject overly long input before token allocation. Preserve first-seen order.
pub fn parse_types(args:&str)->Result<LockTypes,&'static str> {
    if args.len()>1024 {return Err("Too many lock types");}
    let mut out=LockTypes{valid:Vec::new(),unknown:Vec::new()};
    for word in args.split_whitespace() {
        let word=word.to_ascii_lowercase();
        let list=if LOCK_TYPES.contains(&word.as_str()) {&mut out.valid}else{&mut out.unknown};
        if !list.contains(&word) {list.push(word);}
        if out.valid.len()+out.unknown.len()>32 {return Err("Too many lock types");}
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_bounded_and_deduplicated() {
        assert_eq!(parse_types("URL url PHOTO bad BAD").unwrap(),LockTypes{valid:vec!["url".into(),"photo".into()],unknown:vec!["bad".into()]});
        assert!(parse_types("  ").unwrap().valid.is_empty());
        assert!(parse_types(&"x".repeat(1025)).is_err());
        assert!(parse_types(&(0..33).map(|i|format!("bad{i}")).collect::<Vec<_>>().join(" ")).is_err());
        for kind in ["$where","chat_id","_id","url.x"] {assert!(parse_types(kind).unwrap().valid.is_empty());}
    }
}
