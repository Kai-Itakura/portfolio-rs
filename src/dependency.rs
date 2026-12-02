use topcoat::context::{Cx, app_context};
use topcoat::router::RouterBuilder;

use crate::application::about::About;
use crate::infrastructure::in_memory_db::InMemoryDb;
use crate::query_service::stack_panel::stack_panel;
use crate::query_service::timeline::timeline;

pub fn register(builder: RouterBuilder) -> RouterBuilder {
    builder.app_context(
        InMemoryDb::from_v1_data()
            .unwrap_or_else(|error| panic!("data/v1.jsonc is invalid: {error}")),
    )
}

pub fn about(cx: &Cx) -> About {
    let db = app_context::<InMemoryDb>(cx);
    crate::application::about::about(timeline(db), stack_panel(db))
}
