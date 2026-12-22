//! Links that open a maze in the browser app: the maze code after `#code=` in the page's address, then the solver
//! and the theme it was shared with.
//!
//! `https://eendroroy.github.io/amazeing/app/#code=hexagon;41x61;dfs;seed=42&solve=bfs&theme=fjord`

/// The browser app, for links made outside a browser.
pub(super) const WEB_APP: &str = "https://eendroroy.github.io/amazeing/app/";
/// Chat apps and mail can cut longer links; such a maze is better shared as a file.
pub(super) const MAX_LINK: usize = 2000;
const CODE: &str = "code=";
const SOLVER: &str = "solve=";
const THEME: &str = "theme=";

/// What a link carries. The solver and theme are names as written, known to this version or not.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Shared {
    pub(super) code: String,
    pub(super) solver: Option<String>,
    pub(super) theme: Option<String>,
}

/// The link that opens `shared` in the app at `page`; any `#` part of `page` is dropped.
pub(super) fn link(page: &str, shared: &Shared) -> String {
    let page = page.split('#').next().unwrap_or(page);
    let part = |key: &str, value: &Option<String>| {
        value
            .as_ref()
            .map(|value| format!("&{key}{}", escape(value)))
            .unwrap_or_default()
    };
    format!("{page}#{CODE}{}{}{}", escape(&shared.code), part(SOLVER, &shared.solver), part(THEME, &shared.theme))
}

/// What an address's `#` part (with or without the `#`) carries, if it has a maze code that reads.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) fn read(hash: &str) -> Option<Shared> {
    let hash = hash.strip_prefix('#').unwrap_or(hash);
    let value = |key: &str| {
        let value = hash.split('&').find_map(|part| part.strip_prefix(key))?;
        unescape(value).filter(|value| !value.trim().is_empty())
    };
    Some(Shared {
        code: value(CODE)?,
        solver: value(SOLVER),
        theme: value(THEME),
    })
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

    fn only(code: &str) -> Shared {
        Shared {
            code: code.to_owned(),
            ..Shared::default()
        }
    }

    fn read_back(link: &str) -> Option<Shared> {
        read(link.split_once('#').unwrap().1)
    }

    #[test]
    fn a_link_carries_the_code_and_reads_back() {
        let code = "hexagon;41x61;dfs;seed=42;start=0,0;goal=40,60";
        let made = link(WEB_APP, &only(code));
        assert_eq!(made, format!("{WEB_APP}#code={code}"));
        assert_eq!(read_back(&made), Some(only(code)));
    }

    #[test]
    fn a_link_carries_the_solver_and_theme_in_any_order() {
        let shared = Shared {
            solver: Some("a-star".to_owned()),
            theme: Some("fjord".to_owned()),
            ..only("square;9x9;dfs")
        };
        let made = link(WEB_APP, &shared);
        assert_eq!(made, format!("{WEB_APP}#code=square;9x9;dfs&solve=a-star&theme=fjord"));
        assert_eq!(read_back(&made).as_ref(), Some(&shared));
        assert_eq!(read("#theme=fjord&solve=a-star&code=square;9x9;dfs"), Some(shared));
        assert_eq!(read("#code=square;9x9;dfs&solve=&theme=%ZZ"), Some(only("square;9x9;dfs")));
    }

    #[test]
    fn spaces_hashes_ampersands_and_other_scripts_are_escaped() {
        let code = "square;9x9;dfs;text=A & B #1 গোলক";
        let made = link("http://localhost:8080/app/#old", &only(code));
        assert!(made.starts_with("http://localhost:8080/app/#code=square;9x9;dfs;text=A%20%26%20B%20%231%20%E0"));
        assert_eq!(made.matches('#').count(), 1);
        assert_eq!(read_back(&made), Some(only(code)));
    }

    #[test]
    fn a_hash_without_a_readable_code_gives_none() {
        for hash in ["", "#", "#code=", "#code=%20", "#other=1", "#solve=bfs", "#code=%E", "#code=%ZZ", "#code=%FF"] {
            assert_eq!(read(hash), None, "{hash}");
        }
        assert_eq!(read("#x=1&code=square;5x5;dfs"), Some(only("square;5x5;dfs")));
    }
}
