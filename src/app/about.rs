use topcoat::{
    Result,
    context::{Cx, app_context},
    router::{href, page},
    view::{View, view},
};

use crate::application::about::{About, about as about_workflow};
use crate::components::base_layout::base_layout;
use crate::infrastructure::in_memory_db::InMemoryDb;
use crate::query_service::stack_panel::stack_panel;
use crate::query_service::timeline::timeline;

#[page]
pub async fn about() -> Result<impl View> {
    Ok(view! {
        base_layout(
            title: "About",
            <h1>"About"</h1>
            <a href=(href!(super::home))>"home page"</a>
        )
    })
}

fn about_data(cx: &Cx) -> About {
    let db = app_context::<InMemoryDb>(cx);
    about_workflow(timeline(db), stack_panel(db))
}
