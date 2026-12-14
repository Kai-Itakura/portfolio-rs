use topcoat::{
    Result,
    asset::{Asset, asset},
    icon::{IconData, icon, iconify},
    router::href,
    view::{View, class, component, view},
};

use crate::{
    app,
    components::button::{ButtonSize, ButtonVariant, build_button_class},
    site,
};

const LOGO: Asset = asset!("assets/logo.png");
const GITHUB: IconData = iconify::iconify_icon!("lucide:github");
const MAIL: IconData = iconify::iconify_icon!("lucide:mail");

#[component]
pub async fn header() -> Result<impl View> {
    Ok(view! {
        <header
            class="group relative z-3 flex h-14 items-center gap-6.5 \
                   border-b border-border px-[max(18px,3vw)] max-sm:h-13 max-sm:gap-3"
        >
            <span
                class="flex items-center gap-2.25 text-sm font-semibold whitespace-nowrap"
            >
                <img class="size-5.5" src=(LOGO) alt="" width="22" height="22" />
                " Kai Itakura"
            </span>

            <ul class="flex gap-5.5 text-[13.5px] text-muted max-md:hidden">
                <li>
                    <a
                        class="hover:text-fg aria-[current]:text-fg"
                        href=(href!(app::home))
                    >
                        "Home"
                    </a>
                </li>
                <li>
                    <a class="hover:text-fg aria-[current]:text-fg" href="/works">
                        "Works"
                    </a>
                </li>
                <li>
                    <a
                        class="hover:text-fg aria-[current]:text-fg"
                        href=(href!(app::about::about))
                    >
                        "About"
                    </a>
                </li>
            </ul>

            <span class="ml-auto flex items-center gap-2.5">
                <a
                    class=(class!(
                        build_button_class(ButtonVariant::Ghost, ButtonSize::Small),
                        "max-md:hidden",
                    ))
                    href=(site::GITHUB_URL)
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    icon(data: GITHUB, size: 14)
                    "GitHub"
                </a>
                <a
                    class=(build_button_class(ButtonVariant::Primary, ButtonSize::Small))
                    href="#contact"
                >
                    icon(data: MAIL, size: 14)
                    "Contact"
                </a>
                <label
                    class="hidden size-9 cursor-pointer flex-col items-center justify-center \
                           gap-1 rounded-lg border border-border-strong max-md:flex"
                >
                    <input class="absolute size-0 opacity-0" type="checkbox" />
                    <i
                        class="block h-[1.5px] w-3.75 rounded-xs bg-fg transition-transform \
                               duration-200 group-has-checked:translate-y-[2.75px] \
                               group-has-checked:rotate-45"
                    ></i>
                    <i
                        class="block h-[1.5px] w-3.75 rounded-xs bg-fg transition-transform \
                               duration-200 group-has-checked:-translate-y-[2.75px] \
                               group-has-checked:-rotate-45"
                    ></i>
                    <span class="sr-only">"メニュー"</span>
                </label>
            </span>

            <div
                class="absolute inset-x-0 top-full z-4 hidden gap-0.5 border-b border-border \
                       bg-bg px-[max(18px,3vw)] pt-2.5 pb-4 group-has-checked:grid"
            >
                <a
                    class="border-b border-border px-0.5 py-2.75 text-[15px]"
                    href=(href!(app::home))
                >
                    "Home"
                </a>
                <a
                    class="border-b border-border px-0.5 py-2.75 text-[15px]"
                    href="/works"
                >
                    "Works"
                </a>
                <a
                    class="border-b border-border px-0.5 py-2.75 text-[15px]"
                    href=(href!(app::about::about))
                >
                    "About"
                </a>
                <a
                    class=(class!(
                        build_button_class(ButtonVariant::Primary, ButtonSize::Small),
                        "mt-2.5 justify-center",
                    ))
                    href="#contact"
                >
                    icon(data: MAIL, size: 14)
                    "Contact"
                </a>
            </div>
        </header>
    })
}
