//! Paths and URLs: splitting a path into segments, percent-encoding a
//! parameter, and finding the path in a deep link.

/// The decoded segments of `path`. A query, a fragment, empty segments and
/// a trailing `/` are ignored, so `/notes/2/?x=1` is `["notes", "2"]`.
pub fn segments(path: &str) -> Vec<String> {
    let path = path.split(['?', '#']).next().unwrap_or_default();
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .map(decode)
        .collect()
}

/// `text` with every character a path segment may not hold as is written
/// as `%XX`, so a parameter with a `/` or a space stays one segment.
pub fn encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// `text` with every `%XX` replaced by its byte. A `%` that is not followed
/// by two hex digits stays as it is.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = bytes
            .get(index + 1..index + 3)
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        match (bytes[index], hex) {
            (b'%', Some(byte)) => {
                decoded.push(byte);
                index += 3;
            }
            (byte, _) => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// The path a URL opens.
///
/// - `https://example.com/notes/2` and `http://…`: the path after the host,
///   `/notes/2`.
/// - A custom scheme, `myapp://notes/2`: everything after `://`, so the
///   "host" is the first segment, `/notes/2`. `myapp:///notes/2` works too.
/// - A plain path, `/notes/2`, is itself.
pub(crate) fn url_path(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    let web = scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https");
    let path = if web {
        rest.find('/').map_or("", |slash| &rest[slash..])
    } else {
        rest
    };
    format!("/{}", path.trim_start_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_splits_into_decoded_segments() {
        assert_eq!(segments("/"), Vec::<String>::new());
        assert_eq!(segments("/notes/2/"), ["notes", "2"]);
        assert_eq!(segments("/notes/2?draft=1#top"), ["notes", "2"]);
        assert_eq!(segments("/tags/rust%20lang"), ["tags", "rust lang"]);
        assert_eq!(segments("/tags/100%"), ["tags", "100%"]);
    }

    #[test]
    fn a_parameter_is_encoded_into_one_segment() {
        assert_eq!(encode("rust lang/2"), "rust%20lang%2F2");
        assert_eq!(segments(&format!("/{}", encode("a/b ż"))), ["a/b ż"]);
    }

    #[test]
    fn a_url_gives_its_path() {
        assert_eq!(url_path("myapp://notes/2"), "/notes/2");
        assert_eq!(url_path("myapp:///notes/2"), "/notes/2");
        assert_eq!(url_path("myapp://"), "/");
        assert_eq!(url_path("https://example.com/notes/2?x=1"), "/notes/2?x=1");
        assert_eq!(url_path("https://example.com"), "/");
        assert_eq!(url_path("/notes/2"), "/notes/2");
    }
}
