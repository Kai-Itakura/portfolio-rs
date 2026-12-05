mod app;
mod components;
mod domain;
mod infrastructure;
mod query_service;
mod site;
mod workflow;

#[tokio::main]
async fn main() {
    topcoat::start(app::build_router()).await.unwrap();
}
