use topcoat::{
    Result,
    context::{Cx, app_context},
    router::{href, page},
    view::{View, view},
};

use crate::application::about::{About, get_about};
use crate::components::base_layout::base_layout;
use crate::infrastructure::in_memory_db::InMemoryDb;
use crate::query_service::stack_panel::get_stack_panel;
use crate::query_service::timeline::get_timeline;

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

fn get_about_from_context(cx: &Cx) -> About {
    let db = app_context::<InMemoryDb>(cx);
    get_about(|| get_timeline(db), || get_stack_panel(db))
}
