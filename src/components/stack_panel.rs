use topcoat::{
    Result,
    view::{View, component, view},
};

use crate::query_service::stack_panel::StackPanel;

/// 使用件数のパネル。行が 1 つもないカテゴリは出さない
#[component]
pub async fn stack_panel(panel: &StackPanel) -> Result<impl View> {
    Ok(view! {
        <div class="rounded-card border border-border bg-card px-4.5 pt-4.5 pb-5">
            <p class="mb-3.5 font-mono text-[11px] wrap-anywhere text-muted">
                "$ grep -c -o -f tools.txt projects/*"
            </p>
            <div class="grid grid-cols-1 gap-8">
                for category in panel
                    .categories
                    .iter()
                    .filter(|category| !category.rows.is_empty()) {
                    <div>
                        <p
                            class="mb-2 flex items-baseline justify-between gap-3 border-b \
                                   border-border pb-1.75 text-[12px] font-semibold"
                        >
                            <span>(category.name)</span>
                            <span class="font-mono text-[11px] font-normal text-muted">
                                (category.rows.len())
                            </span>
                        </p>
                        <ul
                            class="relative grid grid-cols-2 gap-x-16 \
                                   before:absolute before:inset-y-0 before:left-1/2 \
                                   before:border-l before:border-border before:content-[''] \
                                   max-md:grid-cols-1 max-md:before:hidden"
                        >
                            for row in &category.rows {
                                <li
                                    class="grid grid-cols-[118px_1fr_auto] items-center gap-3 \
                                           py-2 text-[12.5px] max-sm:grid-cols-[104px_1fr_auto] \
                                           max-sm:text-[12px]"
                                >
                                    <span class="font-mono text-fg lowercase">
                                        (row.name.as_str())
                                    </span>
                                    <span class="flex gap-0.75" aria-hidden="true">
                                        for cell in 0..panel.gauge_size {
                                            <i
                                                class=(if cell < row.gauge {
                                                    "size-2.75 rounded-[2px] bg-accent"
                                                } else {
                                                    "size-2.75 rounded-[2px] bg-border"
                                                })
                                            ></i>
                                        }
                                    </span>
                                    <span class="font-mono text-[11px] text-muted">
                                        (to_count_label(row.count))
                                    </span>
                                </li>
                            }
                        </ul>
                    </div>
                }
            </div>
        </div>
    })
}

fn to_count_label(count: usize) -> String {
    if count == 1 {
        "1 project".to_string()
    } else {
        format!("{count} projects")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_count_label_returns_singular_when_count_is_one() {
        assert_eq!(to_count_label(1), "1 project");
    }

    #[test]
    fn to_count_label_returns_plural_when_count_is_not_one() {
        assert_eq!(to_count_label(2), "2 projects");
    }
}
