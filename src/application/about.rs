pub use crate::query_service::stack_panel::{StackPanel, StackPanelCategory, StackPanelRow};
pub use crate::query_service::timeline::{Timeline, TimelineItem};

pub struct About {
    pub timeline: Timeline,
    pub stack_panel: StackPanel,
}

pub fn get_about(timeline: impl Fn() -> Timeline, stack_panel: impl Fn() -> StackPanel) -> About {
    About {
        timeline: timeline(),
        stack_panel: stack_panel(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_about_combines_results_when_both_queries_return() {
        let timeline = || Timeline { items: Vec::new() };
        let stack_panel = || StackPanel {
            categories: Vec::new(),
        };

        let result = get_about(timeline, stack_panel);

        assert!(result.timeline.items.is_empty());
        assert!(result.stack_panel.categories.is_empty());
    }
}
