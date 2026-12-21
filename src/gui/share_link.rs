//! Links that open a maze in the browser app: the maze code after `#code=` in the page's address.
//!
//! `https://eendroroy.github.io/amazeing/app/#code=hexagon;41x61;dfs;seed=42`

/// The browser app, for links made outside a browser.
pub(crate) const WEB_APP: &str = "https://eendroroy.github.io/amazeing/app/";
/// Chat apps and mail can cut longer links; such a maze is better shared as a file.
pub(crate) const MAX_LINK: usize = 2000;
const KEY: &str = "code=";

/// The link that opens `code` in the app at `page`; any `#` part of `page` is dropped.
pub(crate) fn link(page: &str, code: &str) -> String {
    let page = page.split('#').next().unwrap_or(page);
    format!("{page}#{KEY}{}", escape(code))
}

/// The maze code in an address's `#` part (with or without the `#`), if it has one that reads.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn code_in(hash: &str) -> Option<String> {
    let hash = hash.strip_prefix('#').unwrap_or(hash);
    let value = hash.split('&').find_map(|part| part.strip_prefix(KEY))?;
    unescape(value).filter(|code| !code.trim().is_empty())
}

/// Keeps letters, digits and the marks a code is made of; writes every other byte as `%XX`.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~;,=:@/".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Reads `%XX` back into bytes; None for a broken escape or text that is not UTF-8.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn unescape(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_carries_the_code_and_reads_back() {
        let code = "hexagon;41x61;dfs;seed=42;start=0,0;goal=40,60";
        let made = link(WEB_APP, code);
        assert_eq!(made, format!("{WEB_APP}#code={code}"));
        assert_eq!(code_in(made.split_once('#').unwrap().1).as_deref(), Some(code));
    }

    #[test]
    fn spaces_hashes_ampersands_and_other_scripts_are_escaped() {
        let code = "square;9x9;dfs;text=A & B #1 গোলক";
        let made = link("http://localhost:8080/app/#old", code);
        assert!(made.starts_with("http://localhost:8080/app/#code=square;9x9;dfs;text=A%20%26%20B%20%231%20%E0"));
        assert_eq!(made.matches('#').count(), 1);
        assert_eq!(code_in(made.split_once('#').unwrap().1).as_deref(), Some(code));
    }

    #[test]
    fn a_hash_without_a_readable_code_gives_none() {
        for hash in ["", "#", "#code=", "#code=%20", "#other=1", "#code=%E", "#code=%ZZ", "#code=%FF"] {
            assert_eq!(code_in(hash), None, "{hash}");
        }
        assert_eq!(code_in("#x=1&code=square;5x5;dfs").as_deref(), Some("square;5x5;dfs"));
    }
}
