//! A message's own class and id names, kept for its own style elements and kept apart from the app's.
//!
//! Mail is often styled by classes alone (Apple's receipts, anything a CSS-in-JS library wrote): a style element of
//! class rules and next to no inline style. The preview document holds markup of the app's too (folds, cards, the
//! previews of attachments, a printout's header), so a message's element must never carry a name the app's styles
//! know. Every class and id of the message gets [`PREFIX`] (`class="total"` is `class="msg-total"`), which no name
//! of the app starts with, and the class and id selectors of its style elements get the same, so its rules find its
//! elements and nothing else. A class of the app's that the core puts into a message's markup before it is sanitized
//! ([`OURS`]) stays as it is.
//!
//! The `<body>` element is no part of the sanitized fragment, so the class and id of a message's body move to a `div`
//! around the message ([`lift_body`]): its fonts and colors are often set there.

use std::borrow::Cow;
use std::cell::RefCell;

use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{BufferQueue, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer};

/// What a message's class and id names start with; no class or id of the app's does
pub(crate) const PREFIX: &str = "msg-";

/// The classes of the app's that the core writes into a message's markup before it is sanitized, by element: kept
/// as they are
pub(crate) const OURS: [(&str, &str); 3] = [
    // the folds of earlier messages (pe-core fold.rs), styled by the preview document
    ("details", "pe-fold"),
    // the signature in a message being written, which the editor swaps for another account's
    ("div", "pe-signature"),
    // a plain text message (pe-core fold.rs), its lines kept to a length that reads well in a wide reading pane
    ("div", "pe-plain"),
];

/// The value of a `class` attribute of `element` with each name the message's ([`PREFIX`]); the app's own ([`OURS`])
/// kept
pub(crate) fn class_names(element: &str, value: &str) -> String {
    let names: Vec<String> = value
        .split_ascii_whitespace()
        .map(|name| match OURS.contains(&(element, name)) {
            true => name.to_string(),
            false => format!("{PREFIX}{name}"),
        })
        .collect();
    names.join(" ")
}

/// The value of an `id` attribute as the message's ([`PREFIX`]); None for an empty one
pub(crate) fn id(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| format!("{PREFIX}{value}"))
}

/// `html` with the class and id of its `<body>` on a `div` around it, which the sanitizer keeps (it drops the body
/// element itself and keeps what it holds); as it is when its body has neither
pub(crate) fn lift_body(html: &str) -> Cow<'_, str> {
    let has_body = html.as_bytes().windows(5).any(|w| w.eq_ignore_ascii_case(b"<body"));
    let attributes = if has_body { body_names(html) } else { Vec::new() };
    if attributes.is_empty() {
        return Cow::Borrowed(html);
    }
    let mut open = String::from("<div");
    for (name, value) in attributes {
        let value = value.replace('&', "&amp;").replace('"', "&quot;");
        open.push_str(&format!(" {name}=\"{value}\""));
    }
    Cow::Owned(format!("{open}>{html}</div>"))
}

/// The class and id of the first `<body>` start tag of `html`, as an HTML tokenizer finds it (not in a comment, a
/// style element or a title)
fn body_names(html: &str) -> Vec<(&'static str, String)> {
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice(html));
    let tokenizer = Tokenizer::new(BodySink::default(), Default::default());
    // the sink pauses the tokenizer at the body: nothing after it is read
    let _ = tokenizer.feed(&input);
    tokenizer.sink.found.take()
}

#[derive(Default)]
struct BodySink {
    found: RefCell<Vec<(&'static str, String)>>,
}

impl TokenSink for BodySink {
    type Handle = ();

    fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
        let Token::TagToken(tag) = token else {
            return TokenSinkResult::Continue;
        };
        if tag.kind != TagKind::StartTag {
            return TokenSinkResult::Continue;
        }
        // the text of these is no markup, as the tree builder tells the tokenizer
        match &*tag.name {
            "body" => {
                let mut found = self.found.borrow_mut();
                for name in ["class", "id"] {
                    if let Some(attribute) = tag.attrs.iter().find(|attribute| &*attribute.name.local == name) {
                        found.push((name, attribute.value.to_string()));
                    }
                }
                // a pause, which ends the feed: the body was found
                TokenSinkResult::Script(())
            }
            "title" | "textarea" => TokenSinkResult::RawData(RawKind::Rcdata),
            "style" | "xmp" | "iframe" | "noembed" | "noframes" | "noscript" => {
                TokenSinkResult::RawData(RawKind::Rawtext)
            }
            "script" => TokenSinkResult::RawData(RawKind::ScriptData),
            "plaintext" => TokenSinkResult::Plaintext,
            _ => TokenSinkResult::Continue,
        }
    }
}

/// The text of every style element of a sanitized body with its class and id selectors the message's ([`css`]); the
/// sanitizer writes them as `<style>...</style>`
pub(crate) fn style_elements(body: &str) -> String {
    let mut out = String::with_capacity(body.len() + 256);
    let mut rest = body;
    while let Some(at) = rest.find("<style") {
        let Some(open) = rest[at..].find('>').map(|end| at + end + 1) else {
            break;
        };
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let end = rest.find("</style").unwrap_or(rest.len());
        out.push_str(&css(&rest[..end]));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// `css` (a style element's text) with [`PREFIX`] after the `.` of each class selector and the `#` of each id
/// selector. The text is read as CSS reads it: comments and strings are skipped, a selector is what comes before a
/// `{` (nested rules too), and a declaration, which ends at a `;` or `}`, is left as it is, so `#fff` stays a colour.
/// The prefix is plain letters put in front of a name, so it can not end the style element or change what the
/// cleaned text loads ([`crate::css`]).
pub(crate) fn css(css: &str) -> String {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len() + 64);
    // where the selector or declaration at the cursor starts
    let mut start = 0;
    let mut parens = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'*') => i = comment_end(bytes, i),
            b'"' | b'\'' => i = string_end(bytes, i),
            b'\\' => i += 2,
            b'(' => {
                parens += 1;
                i += 1;
            }
            b')' => {
                parens = parens.saturating_sub(1);
                i += 1;
            }
            b'{' if parens == 0 => {
                out.push_str(&selector(&css[start..i]));
                out.push('{');
                i += 1;
                start = i;
            }
            b';' | b'}' if parens == 0 => {
                out.push_str(&css[start..=i]);
                i += 1;
                start = i;
            }
            _ => i += 1,
        }
    }
    out.push_str(&css[start.min(css.len())..]);
    out
}

/// A selector list with its class and id names the message's; an at-rule's prelude (`@media`, `@layer a.b`) as it is
fn selector(text: &str) -> Cow<'_, str> {
    let bytes = text.as_bytes();
    let first = text.trim_start();
    if first.starts_with('@') || !text.contains(['.', '#']) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len() + 32);
    let mut copied = 0;
    // inside an attribute selector, whose value is no selector (`[href$=x.pdf]`)
    let mut brackets = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'*') => i = comment_end(bytes, i),
            b'"' | b'\'' => i = string_end(bytes, i),
            b'\\' => i += 2,
            b'[' => {
                brackets += 1;
                i += 1;
            }
            b']' => {
                brackets = brackets.saturating_sub(1);
                i += 1;
            }
            b'.' | b'#' if brackets == 0 && starts_name(&bytes[i + 1..]) => {
                out.push_str(&text[copied..=i]);
                out.push_str(PREFIX);
                i += 1;
                copied = i;
            }
            _ => i += 1,
        }
    }
    out.push_str(&text[copied..]);
    Cow::Owned(out)
}

/// Whether `bytes` start a CSS name (an ident): a letter, `_`, a character past ASCII or an escape, after one `-` or
/// two; a digit or a second `.` starts none (`.5em`, `#123`)
fn starts_name(bytes: &[u8]) -> bool {
    let start = |b: Option<&u8>, next: Option<&u8>| match b {
        Some(b) if b.is_ascii_alphabetic() || *b == b'_' || *b >= 0x80 => true,
        Some(b'\\') => !matches!(next, None | Some(b'\n' | b'\r' | b'\x0c')),
        _ => false,
    };
    match bytes.first() {
        Some(b'-') => bytes.get(1) == Some(&b'-') || start(bytes.get(1), bytes.get(2)),
        first => start(first, bytes.get(1)),
    }
}

/// Where the comment that starts at `at` (`/*`) ends: after its `*/`, or at the end of the text
fn comment_end(bytes: &[u8], at: usize) -> usize {
    bytes[at + 2..]
        .windows(2)
        .position(|w| w == b"*/")
        .map_or(bytes.len(), |end| at + 2 + end + 2)
}

/// Where the string that starts at `at` ends: after its closing quote, at a line break (a bad string), or at the end
fn string_end(bytes: &[u8], at: usize) -> usize {
    let quote = bytes[at];
    let mut i = at + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'\n' | b'\r' | b'\x0c' => return i,
            b if b == quote => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_and_id_selectors_become_the_message_s() {
        assert_eq!(
            css(".a{color:#fff}#b .c:hover,p.d>#e{margin:.5em}"),
            ".msg-a{color:#fff}#msg-b .msg-c:hover,p.msg-d>#msg-e{margin:.5em}"
        );
    }

    #[test]
    fn rules_inside_media_and_nested_rules_too() {
        assert_eq!(
            css("@media(max-width: 480px){.rtl .x{margin:0;}}.y{color:red;&.z{color:blue}.w{x:y}}"),
            "@media(max-width: 480px){.rtl .x{margin:0;}}.y{color:red;&.z{color:blue}.w{x:y}}"
                .replace(".rtl", ".msg-rtl")
                .replace(".x", ".msg-x")
                .replace(".y", ".msg-y")
                .replace(".z", ".msg-z")
                .replace(".w", ".msg-w")
        );
    }

    #[test]
    fn declarations_strings_comments_and_at_rules_stay() {
        for unchanged in [
            "p{background:#fff;font:12px/1.5 a.b}",
            "p[title=\".a #b\"]{x:y}",
            "a[href$=x.pdf]{x:y}",
            "/* .a{} */p{x:y}",
            "@layer a.b{p{x:y}}",
            "@font-face{font-family:x}",
            "p{content:\".a{\"}",
            "@media (min-resolution: 1.5dppx){p{x:y}}",
            "p{x:url(a.b#c)}",
        ] {
            assert_eq!(css(unchanged), unchanged);
        }
    }

    #[test]
    fn escaped_and_dashed_names() {
        assert_eq!(
            css(".\\31 23{} .a\\:b{} .-x{} .--y{} ._z{} .é{}"),
            ".msg-\\31 23{} .msg-a\\:b{} .msg--x{} .msg---y{} .msg-_z{} .msg-é{}"
        );
        assert_eq!(css(".5{}#1{} .-5{}"), ".5{}#1{} .-5{}");
    }

    #[test]
    fn class_attributes_become_the_message_s_but_the_app_s_own() {
        assert_eq!(class_names("p", " a  b\tc "), "msg-a msg-b msg-c");
        assert_eq!(class_names("details", "pe-fold x"), "pe-fold msg-x");
        assert_eq!(class_names("p", "pe-fold"), "msg-pe-fold");
        assert_eq!(id("main").as_deref(), Some("msg-main"));
        assert_eq!(id(""), None);
    }

    #[test]
    fn the_body_s_names_move_to_a_div() {
        let html = "<html><head><style>.x{}</style><title><body class=t></title></head>\
                    <BODY id=\"m\" class='a &amp; \"b\"' style=\"x\"><p>hi</p></body></html>";
        assert_eq!(
            lift_body(html),
            format!("<div class=\"a &amp; &quot;b&quot;\" id=\"m\">{html}</div>")
        );
        for unchanged in [
            "<p>hi</p>",
            "<body><p>hi</p></body>",
            "<!-- <body class=x> --><p>hi</p>",
        ] {
            assert!(matches!(lift_body(unchanged), Cow::Borrowed(_)), "{unchanged}");
        }
    }
}
