use topcoat::{
    Result,
    context::{Cx, app_context},
    router::{href, page},
    view::{View, component, suspense, view},
};

use crate::components::base_layout::base_layout;
use crate::components::stack_panel::stack_panel;
use crate::infrastructure::in_memory_db::InMemoryDb;
use crate::query_service::stack_panel::get_stack_panel;
use crate::query_service::timeline::{TimelineItem, get_timeline};

#[page]
pub async fn about() -> Result<impl View> {
    Ok(view! {
        base_layout(
            title: "About",
            <h1>"About"</h1>
            <a href=(href!(super::home))>"home page"</a>
            suspense(
                fallback: view! { <p class="px-[max(18px,3vw)] text-muted">"読み込み中…"</p> },
                timeline_section()
            )
            suspense(
                fallback: view! { <p class="px-[max(18px,3vw)] text-muted">"読み込み中…"</p> },
                stack_section()
            )
        )
    })
}

#[component]
async fn timeline_section(cx: &Cx) -> Result<impl View> {
    let timeline = get_timeline(app_context::<InMemoryDb>(cx));
    Ok(view! {
        <section class="px-[max(18px,3vw)] py-[max(34px,4.4vw)]">
            <div class="mb-5.5 max-sm:mb-4">
                <h2 class="text-[clamp(19px,2.2vw,26px)] font-semibold tracking-[-0.035em]">
                    "Timeline"
                </h2>
                <p class="mt-1 text-[13.5px] tracking-normal text-muted">
                    "どの技術で、どれくらいの規模の開発をしてきたか。"
                </p>
            </div>
            <ul class="ml-1.25 border-l border-border">
                for item in &timeline.items {
                    <li
                        class=(if item.end.is_none() {
                            "relative pb-5.5 pl-6.5 last:pb-0 max-sm:pb-4.5 \
                             before:absolute before:top-1.5 before:-left-1.25 before:size-2.25 \
                             before:rounded-full before:bg-accent before:content-[''] \
                             before:shadow-[0_0_0_3px_var(--color-bg),0_0_0_6px_rgb(232_145_60/0.16)]"
                        } else {
                            "relative pb-5.5 pl-6.5 last:pb-0 max-sm:pb-4.5 \
                             before:absolute before:top-1.5 before:-left-1.25 before:size-2.25 \
                             before:rounded-full before:bg-border-strong before:content-[''] \
                             before:shadow-[0_0_0_3px_var(--color-bg)]"
                        })
                    >
                        <p class="font-mono text-[11.5px] text-accent">(to_period_label(item))</p>
                        <p class="mt-0.5 text-[14px] tracking-normal">(item.title.as_str())</p>
                        <p class="mt-0.5 text-[12.5px] tracking-normal text-muted">
                            (item.description.as_str())
                        </p>
                        <p class="mt-1 font-mono text-[11px] text-muted">
                            (item.technologies.join(" · "))
                        </p>
                    </li>
                }
            </ul>
        </section>
    })
}

#[component]
async fn stack_section(cx: &Cx) -> Result<impl View> {
    let panel = get_stack_panel(app_context::<InMemoryDb>(cx));
    Ok(view! {
        <section class="px-[max(18px,3vw)] py-[max(34px,4.4vw)]">
            <div class="mb-5.5 max-sm:mb-4">
                <h2 class="text-[clamp(19px,2.2vw,26px)] font-semibold tracking-[-0.035em]">
                    "Stack"
                </h2>
                <p class="mt-1 text-[13.5px] tracking-normal text-muted">
                    "自己申告の割合ではなく、実務と個人開発で実際に使った案件数です。"
                </p>
            </div>
            stack_panel(panel: &panel)
        </section>
    })
}

/// `2023.01 - 2023.06（6ヶ月）`、継続中は `2026.07 - 現在`
fn to_period_label(item: &TimelineItem) -> String {
    let start = format!(
        "{}.{:02}",
        item.start.year,
        item.start.month.number_from_month()
    );
    match (item.end, item.length_in_months) {
        (Some(end), Some(months)) => format!(
            "{start} - {}.{:02}（{}）",
            end.year,
            end.month.number_from_month(),
            to_length_label(months)
        ),
        _ => format!("{start} - 現在"),
    }
}

/// 12 ヶ月以上は `1年4ヶ月`。ちょうど年で割り切れるときは `1年`
fn to_length_label(months: i32) -> String {
    let (years, rest) = (months / 12, months % 12);
    match (years, rest) {
        (0, _) => format!("{rest}ヶ月"),
        (_, 0) => format!("{years}年"),
        _ => format!("{years}年{rest}ヶ月"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_length_label_returns_months_when_under_a_year() {
        assert_eq!(to_length_label(6), "6ヶ月");
    }

    #[test]
    fn to_length_label_returns_years_only_when_divisible_by_twelve() {
        assert_eq!(to_length_label(24), "2年");
    }

    #[test]
    fn to_length_label_returns_years_and_months_when_over_a_year() {
        assert_eq!(to_length_label(16), "1年4ヶ月");
    }
}
