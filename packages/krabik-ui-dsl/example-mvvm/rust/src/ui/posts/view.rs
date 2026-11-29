//! The posts screen: the list, or a spinner, or the error.

use krabik_ui_dsl::ui::{Color, Column, Container, EdgeInsets, List, Text, TextRole, Widget};

use crate::domain::post::{Post, Posts};
use crate::ui::common::{failure, loading};
use crate::ui::load::Load;
use crate::ui::posts::state::PostsState;
use crate::ui::posts::view_model::PostsMsg;

pub fn view(state: &PostsState) -> Widget<PostsMsg> {
    match &state.posts {
        Load::Idle | Load::Loading => loading(),
        Load::Failed(error) => Column::new()
            .padding(16)
            .width_percent(1.0)
            .child(failure(error, PostsMsg::Load))
            .into(),
        Load::Ready(posts) => list(state, posts),
    }
}

fn list(state: &PostsState, posts: &Posts) -> Widget<PostsMsg> {
    let mut column = Column::new().width_percent(1.0).height_percent(1.0);
    // Why the posts may be old: the refresh failed, or they are the cache.
    let notice = match (&state.notice, posts.from_cache) {
        (Some(error), _) => Some(error.to_string()),
        (None, true) => Some("Offline: showing the posts saved last time.".to_owned()),
        (None, false) => None,
    };
    if let Some(notice) = notice {
        column = column.child(
            Text::new(notice)
                .style(TextRole::BodyMedium)
                .color(Color::ON_ERROR_CONTAINER)
                .background(Color::ERROR_CONTAINER)
                .padding(12)
                .width_percent(1.0),
        );
    }
    column
        .child(
            List::new(posts.items.clone())
                .recycled()
                .on_refresh(PostsMsg::Refresh)
                .refreshing(state.refreshing)
                .key(|post: &Post| post.id.to_string())
                .row(row),
        )
        .into()
}

fn row(post: &Post) -> Widget<PostsMsg> {
    Container::new()
        .width_percent(1.0)
        .padding_each(EdgeInsets::symmetric(16, 12))
        .on_tap(PostsMsg::Open(post.id))
        .accessibility_label(format!("Post {}", post.id))
        .child(
            Column::new()
                .spacing(4)
                .width_percent(1.0)
                .child(Text::new(post.title.clone()).style(TextRole::TitleMedium))
                .child(
                    Text::new(post.body.clone())
                        .style(TextRole::BodyMedium)
                        .color(Color::ON_SURFACE_VARIANT)
                        .max_lines(2)
                        .ellipsis(),
                ),
        )
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::error::AppError;

    fn text_of(widget: &Widget<PostsMsg>) -> String {
        format!("{widget:?}")
    }

    #[test]
    fn every_state_has_a_view() {
        let mut state = PostsState::default();
        assert!(text_of(&view(&state)).contains("Loading"));

        state.posts = Load::Failed(AppError::Offline);
        let failed = text_of(&view(&state));
        assert!(failed.contains("You are offline") && failed.contains("Retry"));

        state.posts = Load::Failed(AppError::NotFound);
        assert!(!text_of(&view(&state)).contains("Retry"));

        state.posts = Load::Ready(Posts {
            items: Vec::new(),
            from_cache: true,
        });
        assert!(text_of(&view(&state)).contains("Offline: showing the posts saved last time."));
    }
}
