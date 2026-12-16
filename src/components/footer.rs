use topcoat::{
    Result,
    view::{View, component, view},
};

use crate::site;

#[component]
pub async fn footer() -> Result<impl View> {
    Ok(view! {
        <footer
            class="flex flex-wrap items-center gap-x-6 gap-y-3 border-t border-border \
                   px-[max(18px,3vw)] py-6 font-mono text-[12.5px] text-muted \
                   max-sm:gap-x-4 max-sm:gap-y-1.5 max-sm:py-5 max-sm:text-[11.5px]"
        >
            <span>"© 2026 Kai Itakura"</span>
            <span>"Built with Rust + Topcoat"</span>
            <span class="ml-auto flex gap-4.5 max-sm:ml-0 max-sm:w-full">
                <a
                    class="hover:text-fg"
                    href=(site::GITHUB_URL)
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    "GitHub"
                </a>
            </span>
        </footer>
    })
}
