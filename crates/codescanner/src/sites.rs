//! Search sites (handover §5.20): the starting six, people's own (`{code}` where the code goes, starting with
//! https://), and the address for a code.

/// The starting list: name and template.
pub const STARTING: [(&str, &str); 6] = [
    ("DuckDuckGo", "https://duckduckgo.com/?q={code}"),
    ("Google", "https://www.google.com/search?q={code}"),
    ("eBay", "https://www.ebay.com.au/sch/i.html?_nkw={code}"),
    (
        "Bunnings",
        "https://www.bunnings.com.au/search/products?q={code}",
    ),
    (
        "Booktopia (books)",
        "https://www.booktopia.com.au/search.ep?keywords={code}",
    ),
    (
        "Discogs (music)",
        "https://www.discogs.com/search/?q={code}&type=all",
    ),
];

/// Why an address can't be a search site, in plain words.
pub fn check(template: &str) -> Result<(), &'static str> {
    let t = template.trim();
    if !t.starts_with("https://") {
        return Err("The address needs to start with https://");
    }
    if !t.contains("{code}") {
        return Err("Put {code} where the code goes");
    }
    if t.chars().any(char::is_whitespace) {
        return Err("The address can't have spaces in it");
    }
    Ok(())
}

/// The address to open for a code.
pub fn address(template: &str, code: &str) -> String {
    template.replace("{code}", &plenty_codes::content::pct_encode(code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites() {
        for (_, t) in STARTING {
            assert!(check(t).is_ok());
        }
        assert!(check("http://x/{code}").is_err());
        assert!(check("https://x/").is_err());
        assert_eq!(
            address("https://x.au/?q={code}", "a b&c"),
            "https://x.au/?q=a%20b%26c"
        );
    }
}
