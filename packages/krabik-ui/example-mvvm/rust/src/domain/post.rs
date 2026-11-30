//! The app's own models. They do not know JSON or HTTP: the repository
//! builds them from whatever the data sources return.

use crate::core::error::{AppError, FieldError};
use crate::core::rail::{check, validate2};

/// A post, as the screens show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Post {
    pub id: u32,
    pub author_id: u32,
    pub title: String,
    pub body: String,
}

/// A comment under a post.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    pub id: u32,
    pub author: String,
    pub email: String,
    pub body: String,
}

/// A post with its comments, for the detail screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostDetail {
    pub post: Post,
    pub comments: Vec<Comment>,
}

/// The list of posts, and whether it came from the cache because the
/// network failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posts {
    pub items: Vec<Post>,
    pub from_cache: bool,
}

/// A post title: trimmed, 3 to 80 characters. Only [`Title::parse`] makes
/// one, so a `Title` is always valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    pub fn parse(text: &str) -> Result<Self, FieldError> {
        let text = text.trim();
        let length = text.chars().count();
        if length < 3 {
            Err(field_error("Title", "Write at least 3 characters."))
        } else if length > 80 {
            Err(field_error("Title", "Keep it under 80 characters."))
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A post body: trimmed, at least 10 characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Body(String);

impl Body {
    pub fn parse(text: &str) -> Result<Self, FieldError> {
        let text = text.trim();
        if text.chars().count() < 10 {
            Err(field_error("Body", "Write at least 10 characters."))
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A post that passed every check and can be sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewPost {
    pub title: Title,
    pub body: Body,
}

impl NewPost {
    /// Checks every field and reports every failure at once, not only the
    /// first: the railway's parallel validation.
    pub fn validate(title: &str, body: &str) -> Result<Self, AppError> {
        validate2(check(Title::parse(title)), check(Body::parse(body)))
            .map(|(title, body)| Self { title, body })
            .map_err(AppError::Invalid)
    }
}

fn field_error(field: &'static str, message: &str) -> FieldError {
    FieldError {
        field,
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_good_post_passes_trimmed() {
        let post = NewPost::validate("  Hello  ", "A body long enough.").unwrap();
        assert_eq!(post.title.as_str(), "Hello");
    }

    #[test]
    fn every_bad_field_is_reported() {
        let Err(AppError::Invalid(errors)) = NewPost::validate("", "short") else {
            panic!("expected both fields to fail");
        };
        let fields: Vec<_> = errors.iter().map(|error| error.field).collect();
        assert_eq!(fields, ["Title", "Body"]);
    }
}
