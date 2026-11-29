//! The post detail screen: the post, then its comments.

use krabik_ui_dsl::ui::{Color, Column, ScrollView, Text, TextRole, Widget};

use crate::domain::post::{Comment, PostDetail};
use crate::ui::common::{failure, loading};
use crate::ui::load::Load;
use crate::ui::post_detail::state::PostDetailState;
use crate::ui::post_detail::view_model::PostDetailMsg;

pub fn view(state: &PostDetailState) -> Widget<PostDetailMsg> {
    match &state.detail {
        Load::Idle | Load::Loading => loading(),
        Load::Failed(error) => Column::new()
            .padding(16)
            .width_percent(1.0)
            .child(failure(error, PostDetailMsg::Load))
            .into(),
        Load::Ready(detail) => content(detail),
    }
}

fn content(detail: &PostDetail) -> Widget<PostDetailMsg> {
    let mut column = Column::new()
        .padding(16)
        .spacing(12)
        .width_percent(1.0)
        .child(Text::new(detail.post.title.clone()).style(TextRole::HeadlineSmall))
        .child(Text::new(detail.post.body.clone()).style(TextRole::BodyLarge))
        .child(
            Text::new(format!("Comments ({})", detail.comments.len()))
                .style(TextRole::TitleMedium)
                .color(Color::PRIMARY),
        );
    for comment in &detail.comments {
        column = column.child(comment_card(comment));
    }
    ScrollView::new()
        .width_percent(1.0)
        .height_percent(1.0)
        .child(column)
        .into()
}

fn comment_card(comment: &Comment) -> Widget<PostDetailMsg> {
    Column::new()
        .padding(12)
        .spacing(4)
        .width_percent(1.0)
        .background(Color::SURFACE_CONTAINER)
        .corner_radius(12)
        .child(Text::new(comment.author.clone()).style(TextRole::TitleSmall))
        .child(
            Text::new(comment.email.clone())
                .style(TextRole::BodySmall)
                .color(Color::ON_SURFACE_VARIANT),
        )
        .child(Text::new(comment.body.clone()).style(TextRole::BodyMedium))
        .into()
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
