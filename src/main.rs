mod app;
mod application;
mod components;
mod dependency;
mod domain;
mod infrastructure;
mod query_service;
mod site;

#[tokio::main]
async fn main() {
    topcoat::start(app::router()).await.unwrap();
}
