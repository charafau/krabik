//! The post detail screen: the post, then its comments.

use krabik_ui_dsl::ui::{Color, Column, ScrollView, Text, TextRole, Widget};
use krabik_ui_dsl::view;

use crate::domain::post::{Comment, PostDetail};
use crate::ui::common::{failure, loading};
use crate::ui::load::Load;
use crate::ui::post_detail::state::PostDetailState;
use crate::ui::post_detail::view_model::PostDetailMsg;

pub fn view(state: &PostDetailState) -> Widget<PostDetailMsg> {
    view! {
        match &state.detail {
            Load::Idle | Load::Loading => loading(),
            Load::Failed(error) => Column(.fill_width, padding: 16) {
                failure(error, PostDetailMsg::Load)
            },
            Load::Ready(detail) => content(detail),
        }
    }
}

fn content(detail: &PostDetail) -> Widget<PostDetailMsg> {
    view! {
        ScrollView(.fill) {
            Column(.fill_width, padding: 16, spacing: 12) {
                Text(detail.post.title.clone(), style: TextRole::HeadlineSmall)
                Text(detail.post.body.clone(), style: TextRole::BodyLarge)
                Text(
                    format!("Comments ({})", detail.comments.len()),
                    style: TextRole::TitleMedium,
                    color: Color::PRIMARY,
                )
                for comment in &detail.comments {
                    comment_card(comment)
                }
            }
        }
    }
}

fn comment_card(comment: &Comment) -> Widget<PostDetailMsg> {
    view! {
        Column(
            .fill_width,
            padding: 12,
            spacing: 4,
            background: Color::SURFACE_CONTAINER,
            corner_radius: 12,
        ) {
            Text(comment.author.clone(), style: TextRole::TitleSmall)
            Text(comment.email.clone(), style: TextRole::BodySmall, color: Color::ON_SURFACE_VARIANT)
            Text(comment.body.clone(), style: TextRole::BodyMedium)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::post::Post;

    #[test]
    fn a_loaded_post_shows_its_comment_count() {
        let state = PostDetailState {
            id: 1,
            detail: Load::Ready(PostDetail {
                post: Post {
                    id: 1,
                    author_id: 1,
                    title: "Title".into(),
                    body: "Body".into(),
                },
                comments: Vec::new(),
            }),
        };
        assert!(format!("{:?}", view(&state)).contains("Comments (0)"));
    }
}
